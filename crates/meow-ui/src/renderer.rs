#[cfg(feature = "gpui")]
use gpui::px;

#[cfg(feature = "gpui")]
pub struct Renderer {
    font_size: f32,
    line_height: f32,
}

#[cfg(feature = "gpui")]
impl Renderer {
    pub fn new() -> Self {
        Self {
            font_size: 14.0,
            line_height: 1.2,
        }
    }

    pub fn font_size_px(&self) -> gpui::AbsoluteLength {
        gpui::AbsoluteLength::Pixels(self.font_size.into())
    }

    pub fn line_height_px(&self) -> gpui::Length {
        px(self.font_size * self.line_height).into()
    }

    pub fn cell_width(&self) -> gpui::Length {
        px(self.font_size * 0.6).into()
    }
}

#[cfg(not(feature = "gpui"))]
pub struct Renderer;

#[cfg(not(feature = "gpui"))]
impl Renderer {
    pub fn new() -> Self {
        Self
    }
}

#[cfg(feature = "gpui")]
impl Default for Renderer {
    fn default() -> Self {
        Self::new()
    }
}
