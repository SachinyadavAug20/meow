//! Preview rendering for EditorView — non-text buffers (image/PDF/binary)
//! and text preview (Markdown/SVG). Kept separate from `view_actions_extra.rs`
//! to stay under the 300 LOC cap.

use crate::preview;
use crate::preview::image_helpers::natural_dimensions;
use crate::preview::markdown_images::resolve_image_path;
use crate::preview::{PreviewState, render_preview_error};
use crate::view::EditorView;
use gpui::{Context, Div, Window};
use meow_core::{
    MarkdownBlock, MarkdownDoc,
    buffer_kind::{BufferKind, PreviewMode},
};
use std::path::Path;

impl EditorView {
    /// Render a non-text buffer (image / PDF / binary) as a dedicated preview.
    pub(crate) fn render_preview_content(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        theme: &crate::theme::Theme,
        s: &crate::view::BufferSnapshot,
    ) -> Div {
        let path = self
            .session
            .workspace
            .active_buffer()
            .and_then(|b| b.path.as_deref())
            .unwrap_or(std::path::Path::new(""))
            .to_path_buf();
        let state = self
            .preview_state
            .as_ref()
            .cloned()
            .unwrap_or_else(|| preview::PreviewState::new(s.kind));
        match s.kind {
            BufferKind::Image | BufferKind::Svg => {
                preview::image::render_image_view(self, window, cx, theme, &path, &state)
            }
            BufferKind::Pdf => {
                preview::pdf::render_pdf_view(self, window, cx, theme, &path, &state)
            }
            BufferKind::Binary => {
                preview::binary::render_binary_view(self, cx, theme, &path, &state)
            }
            BufferKind::Text | BufferKind::Markdown | BufferKind::Mermaid => unreachable!(),
        }
    }

    /// Render a text buffer (Markdown / SVG) in rich preview mode.
    ///
    /// Never panics: missing buffer/state falls back to an error card, and
    /// `parse_markdown` errors render an error card instead of propagating.
    ///
    /// `avail_w` is the content area width available to the preview (computed
    /// in [`EditorView::editor_or_home_content`]); it is used to size the
    /// centered reading column deterministically so headings never collapse to
    // a sliver.
    pub(crate) fn render_text_preview(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        theme: &crate::theme::Theme,
        _s: &crate::view::BufferSnapshot,
        avail_w: f32,
    ) -> Div {
        let path = self
            .session
            .workspace
            .active_buffer()
            .and_then(|b| b.path.as_deref())
            .unwrap_or(std::path::Path::new(""))
            .to_path_buf();
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if ext == "svg" {
            let state = self
                .preview_state
                .as_ref()
                .cloned()
                .unwrap_or_else(|| preview::PreviewState::new(BufferKind::Svg));
            return preview::image::render_image_view(self, window, cx, theme, &path, &state);
        }
        if ext == "mmd" || ext == "mermaid" {
            let Some(buf) = self.session.workspace.active_buffer() else {
                return render_preview_error(
                    theme,
                    "Mermaid preview unavailable",
                    "no active buffer",
                );
            };
            let src = buf.rope.to_string();
            return preview::mermaid::render_mermaid(
                self,
                window,
                cx,
                theme,
                &src,
                path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("diagram"),
            );
        }
        let base_dir = path.parent();
        let Some(buf) = self.session.workspace.active_buffer() else {
            return render_preview_error(theme, "Markdown preview unavailable", "no active buffer");
        };
        let src = buf.rope.to_string();
        // Cache the parsed MarkdownDoc by (buffer_id, revision) so cursor
        // movement, scrolling, and theme changes never re-parse the document.
        let doc = match self.markdown_cache.get(buf.id, buf.revision).cloned() {
            Some(doc) => doc,
            None => match meow_core::parse_markdown(&src) {
                Ok(doc) => {
                    self.markdown_cache.set(buf.id, buf.revision, doc.clone());
                    doc
                }
                Err(err) => {
                    return render_preview_error(theme, "Markdown preview unavailable", &err);
                }
            },
        };
        // Prefetch image dimensions asynchronously so the first frame paints
        // immediately with placeholder dimensions; subsequent renders use the
        // correct size once the background decode completes.
        self.prefetch_image_dimensions(&doc, base_dir, cx);
        preview::markdown::render_markdown_preview(
            self,
            window,
            cx,
            theme,
            Some(path.as_path()),
            &doc,
            base_dir,
            avail_w,
        )
    }

    /// Asynchronously compute and cache natural dimensions for every image in
    /// the given Markdown document so subsequent renders use the correct size
    /// without blocking the UI thread on synchronous decode.
    ///
    /// Called from `render_text_preview` after the initial render so the first
    /// frame paints immediately with placeholder dimensions.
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
                if resolved.exists() && !self.image_dimensions_cache.contains_key(&resolved) {
                    paths.push(resolved);
                }
            }
        }
        if paths.is_empty() {
            return;
        }
        cx.spawn(async move |this, cx| {
            let mut computed: Vec<(std::path::PathBuf, (f32, f32))> = Vec::new();
            for path in paths.iter() {
                if let Some(dims) = natural_dimensions(path) {
                    computed.push((path.clone(), dims));
                }
            }
            if let Some(view) = this.upgrade() {
                view.update(cx, |view, cx| {
                    for (path, dims) in computed {
                        view.image_dimensions_cache.insert(path, dims);
                    }
                    cx.notify();
                })
                .ok();
            }
        })
        .detach();
    }

    /// (Re)install preview state for the active buffer based on its `BufferKind`.
    pub(crate) fn ensure_preview_state(&mut self, kind: BufferKind, cx: &mut Context<Self>) {
        self.preview_state = Some(PreviewState::new(kind));
        cx.notify();
    }

    /// Sync `preview_state` to the active buffer's `BufferKind`/`PreviewMode`.
    pub(crate) fn sync_preview_state(&mut self, cx: &mut Context<Self>) {
        let buf = self.session.workspace.active_buffer();
        let kind = buf.map(|b| b.kind).unwrap_or(BufferKind::Text);
        let mode = buf.map(|b| b.preview_mode).unwrap_or(PreviewMode::Code);
        match kind {
            BufferKind::Text => {
                self.preview_state = Some(PreviewState {
                    kind,
                    mode,
                    zoom: 1.0,
                    fit: true,
                    bg: Default::default(),
                });
                cx.notify();
            }
            _ => self.ensure_preview_state(kind, cx),
        }
    }

    pub(crate) fn set_preview_mode(&mut self, mode: PreviewMode, cx: &mut Context<Self>) {
        if let Some(s) = self.preview_state.as_mut() {
            s.mode = mode;
        }
        if let Some(buf) = self.session.workspace.active_buffer_mut() {
            buf.preview_mode = mode;
        }
        cx.notify();
    }

    pub(crate) fn cycle_preview_mode(&mut self, cx: &mut Context<Self>) {
        // The active buffer's `preview_mode` is the source of truth; fall back
        // to it (not `Code`) when `preview_state` has not been synced yet.
        let current = self
            .preview_state
            .as_ref()
            .map(|s| s.mode)
            .unwrap_or_else(|| {
                self.session
                    .workspace
                    .active_buffer()
                    .map(|b| b.preview_mode)
                    .unwrap_or(PreviewMode::Code)
            });
        let new_mode = match current {
            PreviewMode::Code => PreviewMode::Preview,
            PreviewMode::Preview => PreviewMode::Split,
            PreviewMode::Split => PreviewMode::Code,
        };
        if let Some(s) = self.preview_state.as_mut() {
            s.mode = new_mode;
        }
        if let Some(buf) = self.session.workspace.active_buffer_mut() {
            buf.preview_mode = new_mode;
        }
        cx.notify();
    }

    pub(crate) fn zoom_preview_in(&mut self, cx: &mut Context<Self>) {
        if let Some(s) = self.preview_state.as_mut() {
            s.zoom_in();
        }
        cx.notify();
    }

    pub(crate) fn zoom_preview_out(&mut self, cx: &mut Context<Self>) {
        if let Some(s) = self.preview_state.as_mut() {
            s.zoom_out();
        }
        cx.notify();
    }

    /// Reset image zoom to Fit (100%).
    pub(crate) fn zoom_preview_reset(&mut self, cx: &mut Context<Self>) {
        if let Some(s) = self.preview_state.as_mut() {
            s.zoom_reset();
            s.fit = true;
        }
        cx.notify();
    }

    pub(crate) fn toggle_preview_fit(&mut self, cx: &mut Context<Self>) {
        if let Some(s) = self.preview_state.as_mut() {
            s.fit = !s.fit;
        }
        cx.notify();
    }

    pub(crate) fn cycle_preview_bg(&mut self, cx: &mut Context<Self>) {
        if let Some(s) = self.preview_state.as_mut() {
            s.cycle_bg();
        }
        cx.notify();
    }

    pub(crate) fn pdf_prev_page(&mut self, _cx: &mut Context<Self>) {}

    pub(crate) fn pdf_next_page(&mut self, _cx: &mut Context<Self>) {}
}
