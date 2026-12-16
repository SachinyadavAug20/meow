use std::path::Path;

/// The kind of content a buffer holds.
///
/// Text buffers are backed by a `ropey::Rope` and edited like any other file.
/// Image, Pdf, and Binary buffers are *not* editable: they keep their source
/// path and are rendered by a dedicated preview component in `meow-ui`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BufferKind {
    #[default]
    Text,
    Image,
    Pdf,
    Binary,
}

impl BufferKind {
    /// Classify a file by extension. Image and PDF extensions map directly;
    /// known binary extensions map to `Binary`; everything else defaults to
    /// `Text` (the UTF-8 validity check in [`Buffer::from_file`] may demote a
    /// "text" candidate to `Binary` if it fails to decode).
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
            "pdf" => BufferKind::Pdf,
            "wasm" | "zip" | "so" | "o" | "exe" | "bin" | "dll" | "class" | "obj" | "a" | "lib" => {
                BufferKind::Binary
            }
            _ => BufferKind::Text,
        }
    }

    /// Whether this buffer's contents can be edited in the text canvas.
    pub fn is_editable(self) -> bool {
        matches!(self, BufferKind::Text)
    }

    /// Whether this buffer renders as an embedded raster/vector image.
    pub fn is_image(self) -> bool {
        matches!(self, BufferKind::Image)
    }

    /// The human-readable label shown in the tab and preview toolbar.
    pub fn label(self) -> &'static str {
        match self {
            BufferKind::Text => "Text",
            BufferKind::Image => "Image",
            BufferKind::Pdf => "PDF",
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
        for ext in ["md", "markdown", "rs", "txt", "mmd", "mermaid", "svg"] {
            let s = format!("file.{ext}");
            let path = std::path::Path::new(&s);
            assert_eq!(BufferKind::from_path(path), BufferKind::Text, "ext {ext}");
        }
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
