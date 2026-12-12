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
            background: rgb(0x1e1e1e),
            foreground: rgb(0xd4d4d4),
            cursor: rgb(0xffffff),
            selection: rgb(0x3e3e3e),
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

pub struct HighlightMap;

impl HighlightMap {
    #[cfg(feature = "gpui")]
    pub fn attr_to_color(_attr: u32) -> gpui::Rgba {
        rgb(0xd4d4d4)
    }

    #[cfg(not(feature = "gpui"))]
    pub fn attr_to_color(_attr: u32) -> u32 {
        0xd4d4d4
    }
}
