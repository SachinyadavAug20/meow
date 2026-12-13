use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum EditorAction {
    Attach { cols: u32, rows: u32 },
    KeyInput(String),
    Resize { cols: u32, rows: u32 },
    OpenFile(PathBuf),
    Quit,
}
