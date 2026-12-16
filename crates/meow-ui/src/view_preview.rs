//! Preview rendering for EditorView — non-text buffers (image/PDF/binary)
//! and text preview (Markdown/SVG). Kept separate from `view_actions_extra.rs`
//! to stay under the 300 LOC cap.

use crate::preview;
use crate::preview::render_preview_error;
use crate::view::EditorView;
use gpui::{Context, Div, Window};
use meow_core::buffer_kind::BufferKind;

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
    pub(crate) fn render_text_preview(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        theme: &crate::theme::Theme,
        _s: &crate::view::BufferSnapshot,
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
        preview::markdown::render_markdown_preview(
            self,
            window,
            cx,
            theme,
            Some(path.as_path()),
            &doc,
            base_dir,
        )
    }
}
