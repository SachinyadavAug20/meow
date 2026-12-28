pub use crate::explorer_scroll::scroll_into_view;
use crate::workspace::Workspace;
use meow_core::EditorCommand;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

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
pub struct FileExplorer {
    pub root: PathBuf,
    pub items: Vec<ExplorerItem>,
    pub selected: usize,
    pub expanded: HashSet<PathBuf>,
    pub prompt: Option<ExplorerPrompt>,
    /// Live inline tree filter. Non-empty strings filter visible entries to
    /// those whose path contains the filter (case-insensitive), always keeping
    /// ancestor folders of matching files so matches stay reachable.
    pub filter: String,
}

impl FileExplorer {
    pub fn new(root: &Path) -> Self {
        let items = crate::explorer_tree::scan_dir(root, 0, &HashSet::new());
        let selected = 0;
        Self {
            root: root.to_path_buf(),
            items,
            selected,
            expanded: HashSet::new(),
            prompt: None,
            filter: String::new(),
        }
    }

    pub fn refresh(&mut self) {
        self.items = crate::explorer_tree::scan_dir(&self.root, 0, &self.expanded);
        self.selected = self.selected.min(self.items.len().saturating_sub(1));
    }

    /// Reveal `target` in the tree: expand every ancestor directory from the
    /// root down to `target.parent()`, rebuild the flattened list, and select
    /// the exact row of `target` (falling back to `0` when there is no match).
    pub fn reveal_path(&mut self, target: &Path) {
        let Ok(target) = target.canonicalize() else {
            self.selected = 0;
            return;
        };
        let Ok(root) = self.root.canonicalize() else {
            self.selected = 0;
            return;
        };

        // Expand every ancestor directory from `root` down to `target.parent()`.
        let mut ancestors: Vec<PathBuf> = Vec::new();
        let mut cur = target.parent();
        while let Some(p) = cur {
            if p == root {
                break;
            }
            ancestors.push(p.to_path_buf());
            cur = p.parent();
        }
        ancestors.reverse();
        for a in &ancestors {
            self.expanded.insert(a.clone());
        }

        self.refresh();

        // Select the exact row of `target`, falling back to `0`. Compare the
        // canonicalized target against each item path (raw first, then
        // canonicalized) so deeply nested files match even if `self.root` was
        // stored non-canonicalized.
        self.selected = self
            .items
            .iter()
            .position(|i| i.path == target)
            .or_else(|| {
                self.items
                    .iter()
                    .position(|i| i.path.canonicalize().ok().as_ref() == Some(&target))
            })
            .unwrap_or(0);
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

    /// Set the live inline tree filter and re-clamp the selection.
    pub fn set_filter(&mut self, filter: String) {
        self.filter = filter;
        self.selected = self.selected.min(self.items.len().saturating_sub(1));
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
                // Reject path traversal (`..` segments), NUL bytes, and
                // absolute paths (leading `/`) so a new folder is always
                // created inside the selected parent, never at filesystem root.
                if name.contains("..") || name.contains('\0') || name.starts_with('/') {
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
                // Reject path traversal (`..` segments) and NUL bytes.
                if name.contains("..") || name.contains('\0') {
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
