use crate::workspace::Workspace;
use meow_core::EditorCommand;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Names skipped when scanning directories for the explorer / grep / finder.
const IGNORED: &[&str] = &[".git", "target", "node_modules", ".DS_Store", "tmp_qa"];

/// A flattened, indented file-tree entry produced by `scan_dir`.
#[derive(Debug, Clone)]
pub struct ExplorerItem {
    pub path: PathBuf,
    pub name: String,
    pub is_dir: bool,
    pub depth: usize,
    /// Whether this directory is currently expanded.
    pub expanded: bool,
}

/// Action requested from an inline explorer prompt (`a`/`r`/`d`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExplorerAction {
    Create,
    Rename,
    Delete,
}

/// State of an inline explorer prompt (create / rename / delete).
#[derive(Debug, Clone)]
pub struct ExplorerPrompt {
    pub action: ExplorerAction,
    pub buf: String,
}

/// Interactive file explorer: a recursive, expandable directory tree.
///
/// The explorer keeps its own flattened item list and expanded-directory set.
/// Filesystem mutations (create / rename / delete / refresh) also rebuild
/// `Workspace::file_tree` so the sidebar and the disk stay in sync.
pub struct FileExplorer {
    pub root: PathBuf,
    pub items: Vec<ExplorerItem>,
    pub selected: usize,
    pub expanded: HashSet<PathBuf>,
    pub prompt: Option<ExplorerPrompt>,
}

impl FileExplorer {
    pub fn new(root: &Path) -> Self {
        let items = scan_dir(root, 0, &HashSet::new());
        let selected = 0;
        Self {
            root: root.to_path_buf(),
            items,
            selected,
            expanded: HashSet::new(),
            prompt: None,
        }
    }

    pub fn refresh(&mut self) {
        self.items = scan_dir(&self.root, 0, &self.expanded);
        self.selected = self.selected.min(self.items.len().saturating_sub(1));
    }

    /// Move the selection cursor by `dir` (positive = down), clamping to the
    /// item list. Wraps around at the ends for friendlier navigation.
    pub fn move_selected(&mut self, dir: isize) {
        if self.items.is_empty() {
            return;
        }
        let n = self.items.len();
        let mut idx = self.selected;
        if dir > 0 {
            idx = (idx + dir as usize) % n;
        } else if dir < 0 {
            idx = (idx + n.saturating_sub((-dir) as usize % n)) % n;
        }
        self.selected = idx;
    }

    /// Toggle expansion of the selected directory, or select its first child
    /// if already expanded.
    pub fn toggle_dir(&mut self) {
        let Some(item) = self.items.get(self.selected) else {
            return;
        };
        if !item.is_dir {
            return;
        }
        if self.expanded.contains(&item.path) {
            self.expanded.remove(&item.path);
        } else {
            self.expanded.insert(item.path.clone());
        }
        self.refresh();
    }

    /// Collapse the selected directory, or jump to its parent directory.
    pub fn go_parent(&mut self) {
        let Some(item) = self.items.get(self.selected) else {
            return;
        };
        if item.is_dir && self.expanded.contains(&item.path) {
            self.expanded.remove(&item.path);
            self.refresh();
            return;
        }
        let Some(parent) = item.path.parent() else {
            return;
        };
        let parent = parent.to_path_buf();
        let parent_idx = self
            .items
            .iter()
            .enumerate()
            .rev()
            .find_map(|(i, it)| (it.depth < item.depth && it.path == parent).then_some(i));
        if let Some(idx) = parent_idx {
            self.selected = idx;
        }
    }

    pub fn selected_item(&self) -> Option<&ExplorerItem> {
        self.items.get(self.selected)
    }

    /// Returns `EditorCommand::OpenFile` for the selected file, or `None` for
    /// a directory (directories are toggled with `toggle_dir` instead).
    pub fn open_selected(&self) -> Option<EditorCommand> {
        let item = self.selected_item()?;
        if item.is_dir {
            None
        } else {
            Some(EditorCommand::OpenFile(item.path.clone()))
        }
    }

    /// Begin an inline prompt for `action`.
    pub fn start_prompt(&mut self, action: ExplorerAction) {
        let buf = match action {
            ExplorerAction::Rename => self
                .selected_item()
                .map(|i| i.name.clone())
                .unwrap_or_default(),
            _ => String::new(),
        };
        self.prompt = Some(ExplorerPrompt { action, buf });
    }

    /// Feed a character into the active prompt.
    pub fn prompt_char(&mut self, c: char) {
        if let Some(p) = self.prompt.as_mut() {
            p.buf.push(c);
        }
    }

    /// Backspace in the active prompt.
    pub fn prompt_backspace(&mut self) {
        if let Some(p) = self.prompt.as_mut() {
            p.buf.pop();
        }
    }

    /// Confirm the active prompt, performing the filesystem mutation and
    /// returning any editor commands (e.g. open the newly created file).
    pub fn prompt_confirm(&mut self, ws: &mut Workspace) -> Option<EditorCommand> {
        let prompt = self.prompt.take()?;
        let item = self.selected_item()?;
        let is_dir = item.is_dir;
        let path = item.path.clone();
        let result = match prompt.action {
            ExplorerAction::Create => {
                let parent = if is_dir {
                    path
                } else {
                    path.parent()?.to_path_buf()
                };
                let name = prompt.buf.trim();
                if name.is_empty() {
                    return None;
                }
                let new_is_dir = name.ends_with('/');
                let name = name.trim_end_matches('/');
                let new_path = parent.join(name);
                if new_is_dir {
                    std::fs::create_dir_all(&new_path).ok()?;
                } else {
                    std::fs::File::create(&new_path).ok()?;
                }
                ws.build_file_tree();
                self.refresh();
                if !new_is_dir {
                    Some(EditorCommand::OpenFile(new_path))
                } else {
                    None
                }
            }
            ExplorerAction::Rename => {
                let name = prompt.buf.trim();
                if name.is_empty() || name == item.name {
                    return None;
                }
                let parent = path.parent()?;
                let new_path = parent.join(name);
                std::fs::rename(&path, &new_path).ok()?;
                ws.build_file_tree();
                self.refresh();
                Some(EditorCommand::OpenFile(new_path))
            }
            ExplorerAction::Delete => {
                // Confirmation (`y`) is required to actually remove the entry.
                if prompt.buf.trim() != "y" {
                    return None;
                }
                if is_dir {
                    std::fs::remove_dir_all(&path).ok()?;
                } else {
                    std::fs::remove_file(&path).ok()?;
                }
                ws.build_file_tree();
                self.refresh();
                None
            }
        };
        self.selected = self.selected.min(self.items.len().saturating_sub(1));
        result
    }
}

/// Recursively scan `dir` into a flattened list of `ExplorerItem`s.
///
/// Directories are listed before files, both sorted alphabetically. Entries
/// matching `IGNORED` are skipped. Only directories present in `expanded` are
/// recursed into.
fn scan_dir(dir: &Path, depth: usize, expanded: &HashSet<PathBuf>) -> Vec<ExplorerItem> {
    let mut items: Vec<ExplorerItem> = Vec::new();
    let Ok(read_dir) = std::fs::read_dir(dir) else {
        return items;
    };

    let mut entries: Vec<_> = read_dir
        .filter_map(|e| e.ok())
        .filter(|e| {
            let name = e.file_name();
            let name_str = name.to_string_lossy();
            !IGNORED.contains(&name_str.as_ref())
        })
        .collect();

    entries.sort_by(|a, b| {
        let a_dir = a.file_type().is_ok_and(|ft| ft.is_dir());
        let b_dir = b.file_type().is_ok_and(|ft| ft.is_dir());
        match (a_dir, b_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.file_name().cmp(&b.file_name()),
        }
    });

    for entry in entries {
        let path = entry.path();
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        let is_dir = entry.file_type().is_ok_and(|ft| ft.is_dir());
        let item_expanded = is_dir && expanded.contains(&path);
        items.push(ExplorerItem {
            path: path.clone(),
            name,
            is_dir,
            depth,
            expanded: item_expanded,
        });
        if is_dir && expanded.contains(&path) {
            let mut children = scan_dir(&path, depth + 1, expanded);
            items.append(&mut children);
        }
    }
    items
}
