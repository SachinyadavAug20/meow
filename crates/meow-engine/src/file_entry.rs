use std::path::PathBuf;

/// A single entry in the workspace file tree.
#[derive(Debug, Clone)]
pub struct FileEntry {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub open: bool,
    pub children: Vec<FileEntry>,
}

impl FileEntry {
    pub fn new(path: PathBuf) -> Self {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let is_dir = path.is_dir();
        Self {
            path,
            name,
            is_dir,
            open: false,
            children: Vec::new(),
        }
    }
}
