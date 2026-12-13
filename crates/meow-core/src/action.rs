use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum EditorAction {
    Attach {
        cols: u32,
        rows: u32,
    },
    KeyInput(String),
    Resize {
        cols: u32,
        rows: u32,
    },
    OpenFile(PathBuf),
    Quit,
    /// Mouse event from Neovim's `nvim_input_mouse`.
    Mouse {
        button: String,
        action: String,
        modifier: String,
        grid: u32,
        row: u32,
        col: u32,
    },
}
