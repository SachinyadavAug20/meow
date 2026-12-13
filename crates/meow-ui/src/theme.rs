#[cfg(feature = "gpui")]
use gpui::rgb;

#[cfg(feature = "gpui")]
pub struct Theme {
    pub background: gpui::Rgba,
    pub foreground: gpui::Rgba,
    pub cursor: gpui::Rgba,
    pub selection: gpui::Rgba,
}

#[cfg(feature = "gpui")]
impl Theme {
    pub fn dark() -> Self {
        Self {
            // Tokyo Night style high-contrast dark palette.
            background: rgb(0x1a1b26),
            foreground: rgb(0xc0caf5),
            cursor: rgb(0x7aa2f7),
            selection: rgb(0x33467c),
        }
    }
}

#[cfg(not(feature = "gpui"))]
pub struct Theme;

#[cfg(not(feature = "gpui"))]
impl Theme {
    pub fn dark() -> Self {
        Self
    }
}

#[cfg(feature = "gpui")]
impl Default for Theme {
    fn default() -> Self {
        Self::dark()
    }
}
