/// Editor mode (Vim-style modal editing).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Normal,
    Insert,
    Visual,
    VisualLine,
    Replace,
    Command,
    Search {
        forward: bool,
    },
    FilePicker,
}

/// Shape of the text cursor for the given mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorShape {
    #[default]
    Block,
    Vertical,
    Horizontal,
}

impl Mode {
    /// Returns the cursor shape appropriate for this mode.
    pub fn cursor_shape(self) -> CursorShape {
        match self {
            Mode::Insert => CursorShape::Vertical,
            Mode::Replace => CursorShape::Horizontal,
            Mode::Normal
            | Mode::Visual
            | Mode::VisualLine
            | Mode::Command
            | Mode::Search { .. }
            | Mode::FilePicker => CursorShape::Block,
        }
    }

    /// Returns `true` if the mode accepts direct text input (insert-like).
    pub fn is_text_input(self) -> bool {
        matches!(self, Mode::Insert | Mode::Replace)
    }

    /// Returns `true` if the mode shows a command/search input line.
    pub fn is_command_line(self) -> bool {
        matches!(self, Mode::Command | Mode::Search { .. } | Mode::FilePicker)
    }

    /// Returns a short display label for the mode (used in the status bar pill).
    pub fn label(self) -> &'static str {
        match self {
            Mode::Normal => "NORMAL",
            Mode::Insert => "INSERT",
            Mode::Visual => "VISUAL",
            Mode::VisualLine => "VIS-LINE",
            Mode::Replace => "REPLACE",
            Mode::Command => "COMMAND",
            Mode::Search { .. } => "SEARCH",
            Mode::FilePicker => "PICKER",
        }
    }
}
