use std::path::Path;

/// The kind of content a buffer holds.
///
/// Text and Markdown buffers are backed by a `ropey::Rope` and edited like any
/// other file. Image, Svg, Pdf, Mermaid, and Binary buffers are *not* editable
/// (except Mermaid which is editable text with a preview): they keep their
/// source path and are rendered by a dedicated preview component in `meow-ui`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BufferKind {
    #[default]
    Text,
    Image,
    Svg,
    Pdf,
    Markdown,
    Mermaid,
    Binary,
}

impl BufferKind {
    /// Classify a file by extension *first*, before any UTF-8 decoding.
    ///
    /// Image, SVG, PDF, Markdown, Mermaid, and known binary extensions map
    /// directly. Everything else defaults to `Text` — [`Buffer::from_file`]
    /// will demote it to `Binary` if the raw bytes are not valid UTF-8.
    pub fn from_path(path: &Path) -> Self {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        match ext.as_str() {
            "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "ico" | "tiff" | "tif" | "avif" => {
                BufferKind::Image
            }
            "svg" => BufferKind::Svg,
            "pdf" => BufferKind::Pdf,
            "md" | "markdown" | "mdx" => BufferKind::Markdown,
            "mmd" | "mermaid" => BufferKind::Mermaid,
            "wasm" | "zip" | "so" | "o" | "exe" | "bin" | "dll" | "class" | "obj" | "a" | "lib" => {
                BufferKind::Binary
            }
            _ => BufferKind::Text,
        }
    }

    /// Whether this buffer's contents can be edited in the text canvas.
    pub fn is_editable(self) -> bool {
        matches!(
            self,
            BufferKind::Text | BufferKind::Markdown | BufferKind::Mermaid | BufferKind::Svg
        )
    }

    /// Whether this buffer renders as an embedded raster/vector image.
    pub fn is_image(self) -> bool {
        matches!(self, BufferKind::Image | BufferKind::Svg)
    }

    /// Default preview mode when opening a file of this kind.
    ///
    /// Image and SVG buffers open directly into the rendered preview; all other
    /// kinds open in the editable Code canvas (Code/Split/Preview can still be
    /// cycled via the breadcrumb pill or Ctrl+Shift+V).
    pub fn default_preview_mode(self) -> PreviewMode {
        match self {
            // Non-editable media buffers open directly into their rendered
            // preview; the breadcrumb pill / Ctrl+Shift+V can still cycle to
            // Code or Split.
            BufferKind::Image | BufferKind::Svg | BufferKind::Pdf | BufferKind::Binary => {
                PreviewMode::Preview
            }
            _ => PreviewMode::Code,
        }
    }

    /// The human-readable label shown in the tab and preview toolbar.
    pub fn label(self) -> &'static str {
        match self {
            BufferKind::Text => "Text",
            BufferKind::Image => "Image",
            BufferKind::Svg => "SVG",
            BufferKind::Pdf => "PDF",
            BufferKind::Markdown => "Markdown",
            BufferKind::Mermaid => "Mermaid",
            BufferKind::Binary => "Binary",
        }
    }
}

/// How a `Text` buffer is displayed in its tab.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PreviewMode {
    /// Plain text editor canvas (default).
    #[default]
    Code,
    /// Rendered rich preview (Markdown / SVG).
    Preview,
    /// Side-by-side code editor + live preview.
    Split,
}

impl PreviewMode {
    pub fn label(self) -> &'static str {
        match self {
            PreviewMode::Code => "Code",
            PreviewMode::Preview => "Preview",
            PreviewMode::Split => "Split",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buffer_kind_from_path_images() {
        for ext in [
            "png", "jpg", "jpeg", "webp", "gif", "bmp", "ico", "tiff", "avif",
        ] {
            let s = format!("file.{ext}");
            let path = std::path::Path::new(&s);
            assert_eq!(BufferKind::from_path(path), BufferKind::Image, "ext {ext}");
        }
    }

    #[test]
    fn buffer_kind_from_path_pdf() {
        assert_eq!(
            BufferKind::from_path(std::path::Path::new("doc.pdf")),
            BufferKind::Pdf
        );
    }

    #[test]
    fn buffer_kind_from_path_binary() {
        for ext in ["wasm", "zip", "so", "o", "exe", "bin", "dll"] {
            let s = format!("file.{ext}");
            let path = std::path::Path::new(&s);
            assert_eq!(BufferKind::from_path(path), BufferKind::Binary, "ext {ext}");
        }
    }

    #[test]
    fn buffer_kind_from_path_text_defaults() {
        for ext in ["rs", "txt"] {
            let s = format!("file.{ext}");
            let path = std::path::Path::new(&s);
            assert_eq!(BufferKind::from_path(path), BufferKind::Text, "ext {ext}");
        }
    }

    #[test]
    fn buffer_kind_from_path_svg() {
        assert_eq!(
            BufferKind::from_path(std::path::Path::new("file.svg")),
            BufferKind::Svg
        );
    }

    #[test]
    fn buffer_kind_from_path_markdown() {
        for ext in ["md", "markdown", "mdx"] {
            let s = format!("file.{ext}");
            let path = std::path::Path::new(&s);
            assert_eq!(
                BufferKind::from_path(path),
                BufferKind::Markdown,
                "ext {ext}"
            );
        }
    }

    #[test]
    fn buffer_kind_from_path_mermaid() {
        for ext in ["mmd", "mermaid"] {
            let s = format!("file.{ext}");
            let path = std::path::Path::new(&s);
            assert_eq!(
                BufferKind::from_path(path),
                BufferKind::Mermaid,
                "ext {ext}"
            );
        }
    }

    #[test]
    fn buffer_kind_is_editable() {
        assert!(BufferKind::Text.is_editable());
        assert!(BufferKind::Markdown.is_editable());
        assert!(BufferKind::Mermaid.is_editable());
        assert!(BufferKind::Svg.is_editable());
        assert!(!BufferKind::Image.is_editable());
        assert!(!BufferKind::Pdf.is_editable());
        assert!(!BufferKind::Binary.is_editable());
    }

    #[test]
    fn buffer_kind_is_image() {
        assert!(BufferKind::Image.is_image());
        assert!(BufferKind::Svg.is_image());
        assert!(!BufferKind::Text.is_image());
        assert!(!BufferKind::Pdf.is_image());
        assert!(!BufferKind::Binary.is_image());
    }

    #[test]
    fn buffer_kind_demotes_non_utf8_to_binary() {
        let path = std::path::Path::new("file.bin");
        assert_eq!(BufferKind::from_path(path), BufferKind::Binary);
    }

    #[test]
    fn preview_mode_labels() {
        assert_eq!(PreviewMode::Code.label(), "Code");
        assert_eq!(PreviewMode::Preview.label(), "Preview");
        assert_eq!(PreviewMode::Split.label(), "Split");
    }
}
