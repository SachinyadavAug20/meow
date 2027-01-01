//! Pure-Rust workspace TODO/FIXME/HACK/BUG scanner.
//!
//! Walks a workspace root and collects tagged comments (`TODO:`, `FIXME:`,
//! `BUG:`, `HACK:`) as `TodoItem`s. Zero GUI, zero async — pure `std`.

use std::io::Read;
use std::path::Path;

/// A todo tag, ordered by display priority (Bug first).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TodoTag {
    Fixme,
    Bug,
    Todo,
    Hack,
    Note,
}

/// One tagged comment found in the workspace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodoItem {
    /// Path relative to the workspace root.
    pub rel_path: String,
    /// 0-based line number.
    pub line: usize,
    /// The tag found on the line.
    pub tag: TodoTag,
    /// Comment text after the tag (trimmed).
    pub text: String,
}

impl TodoTag {
    /// Display priority: lower = shown first (Bug → Fixme → Hack → Todo → Note).
    pub fn priority(self) -> u8 {
        match self {
            TodoTag::Bug => 0,
            TodoTag::Fixme => 1,
            TodoTag::Hack => 2,
            TodoTag::Todo => 3,
            TodoTag::Note => 4,
        }
    }

    /// Uppercase tag label rendered in the badge, e.g. `BUG`.
    pub fn label(self) -> &'static str {
        match self {
            TodoTag::Bug => "BUG",
            TodoTag::Fixme => "FIXME",
            TodoTag::Todo => "TODO",
            TodoTag::Hack => "HACK",
            TodoTag::Note => "NOTE",
        }
    }
}

const MAX_FILE_BYTES: u64 = 512 * 1024;
/// Directories never descended into.
const SKIP_DIRS: &[&str] = &[".git", "target", "node_modules", ".meow", "dist", "build"];
/// Whole-word tags (uppercase, with colon) — normal English prose like
/// "todo" is intentionally not matched.
const TAGS: &[(TodoTag, &str)] = &[
    (TodoTag::Bug, "BUG:"),
    (TodoTag::Fixme, "FIXME:"),
    (TodoTag::Hack, "HACK:"),
    (TodoTag::Todo, "TODO:"),
    (TodoTag::Note, "NOTE:"),
];

/// Scan `root` for tagged comments, returning at most `max_items` sorted by
/// priority (Bug → Fixme → Hack → Todo) then path then line.
pub fn scan_workspace_todos(root: &Path, max_items: usize) -> Vec<TodoItem> {
    let mut items: Vec<TodoItem> = Vec::new();
    let _ = scan_dir(root, root, &mut items);
    items.sort_by(|a, b| {
        a.tag
            .priority()
            .cmp(&b.tag.priority())
            .then_with(|| a.rel_path.cmp(&b.rel_path))
            .then_with(|| a.line.cmp(&b.line))
    });
    items.truncate(max_items);
    items
}

fn scan_dir(dir: &Path, root: &Path, items: &mut Vec<TodoItem>) -> std::io::Result<()> {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };
    let mut entries: Vec<_> = entries.filter_map(|e| e.ok()).collect();
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if SKIP_DIRS.iter().any(|&d| name == d) {
                continue;
            }
            let _ = scan_dir(&path, root, items);
        } else if path.is_file() {
            if let Ok(meta) = entry.metadata()
                && meta.len() > MAX_FILE_BYTES
            {
                continue;
            }
            if is_binary(&path) {
                continue;
            }
            scan_file(&path, root, items);
        }
    }
    Ok(())
}

fn scan_file(path: &Path, root: &Path, items: &mut Vec<TodoItem>) {
    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return,
    };
    let rel = path
        .strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .to_string();
    for (line_idx, line) in content.lines().enumerate() {
        if let Some((tag, text)) = extract_tag(line) {
            items.push(TodoItem {
                rel_path: rel.clone(),
                line: line_idx,
                tag,
                text,
            });
        }
    }
}

/// Find the highest-priority whole-word tag on `line`, returning the tag and
/// the comment text after it.
fn extract_tag(line: &str) -> Option<(TodoTag, String)> {
    for (tag, tag_str) in TAGS {
        if let Some(pos) = whole_word_pos(line, tag_str) {
            let text = line[pos + tag_str.len()..].trim().to_string();
            return Some((*tag, text));
        }
    }
    None
}

/// Position of `tag` in `line` at a whole-word boundary (char before is not
/// alphanumeric/underscore), so `DEBUG:` does not match `BUG:` and lowercase
/// `todo:` never matches.
fn whole_word_pos(line: &str, tag: &str) -> Option<usize> {
    let bytes = line.as_bytes();
    let mut start = 0;
    while let Some(pos) = line[start..].find(tag) {
        let abs = start + pos;
        if abs == 0 || !is_word_char(bytes[abs - 1]) {
            return Some(abs);
        }
        start = abs + 1;
    }
    None
}

fn is_word_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Returns `true` when `path` appears to be a binary file (a NUL byte within
/// the first 4 KB).
fn is_binary(path: &Path) -> bool {
    let Ok(file) = std::fs::File::open(path) else {
        return true;
    };
    let mut reader = std::io::BufReader::new(file);
    let mut buf = [0u8; 4096];
    loop {
        let n = match reader.read(&mut buf) {
            Ok(n) => n,
            Err(_) => return true,
        };
        if n == 0 {
            return false;
        }
        if buf[..n].contains(&0) {
            return true;
        }
        if n < 4096 {
            return false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    static COUNTER: AtomicU32 = AtomicU32::new(0);

    fn temp_dir() -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("meow-todo-test-{}-{:06x}", std::process::id(), n));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(root: &Path, rel: &str, content: &str) -> PathBuf {
        let p = root.join(rel);
        if let Some(parent) = p.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(&p, content).unwrap();
        p
    }

    #[test]
    fn detects_all_four_tags_case_sensitive() {
        let root = temp_dir();
        write(
            &root,
            "a.rs",
            "// TODO: do this\n// FIXME: fix that\n// BUG: broken\n// HACK: ugly\n",
        );
        let items = scan_workspace_todos(&root, 500);
        assert_eq!(items.len(), 4);
        // Priority: BUG, FIXME, HACK, TODO.
        assert_eq!(items[0].tag, TodoTag::Bug);
        assert_eq!(items[0].text, "broken");
        assert_eq!(items[1].tag, TodoTag::Fixme);
        assert_eq!(items[1].text, "fix that");
        assert_eq!(items[2].tag, TodoTag::Hack);
        assert_eq!(items[3].tag, TodoTag::Todo);
        assert_eq!(items[3].text, "do this");
        // 0-based lines.
        assert_eq!(items[3].line, 0);
        assert_eq!(items[0].line, 2);
    }

    #[test]
    fn ignores_lowercase_todo_prose() {
        let root = temp_dir();
        write(
            &root,
            "a.rs",
            "todo: not a tag\nToDo: not a tag\n// this is a todo item\nDEBUG: not a bug\n",
        );
        let items = scan_workspace_todos(&root, 500);
        assert!(items.is_empty(), "expected no matches, got {items:?}");
    }

    #[test]
    fn skips_git_and_target() {
        let root = temp_dir();
        write(&root, ".git/todo.rs", "// TODO: in git\n");
        write(&root, "target/todo.rs", "// TODO: in target\n");
        write(&root, "keep.rs", "// TODO: keep me\n");
        let items = scan_workspace_todos(&root, 500);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].rel_path, "keep.rs");
    }

    #[test]
    fn sorts_by_priority_then_path_then_line() {
        let root = temp_dir();
        write(&root, "z.rs", "// TODO: late\n");
        write(&root, "a.rs", "// BUG: early\n");
        write(&root, "b.rs", "// TODO: second\n// BUG: first\n");
        let items = scan_workspace_todos(&root, 500);
        assert_eq!(items.len(), 4);
        assert_eq!(items[0].tag, TodoTag::Bug);
        assert_eq!(items[0].rel_path, "a.rs");
        assert_eq!(items[1].tag, TodoTag::Bug);
        assert_eq!(items[1].rel_path, "b.rs");
        assert_eq!(items[1].line, 1);
        assert_eq!(items[2].tag, TodoTag::Todo);
        assert_eq!(items[2].rel_path, "b.rs");
        assert_eq!(items[3].tag, TodoTag::Todo);
        assert_eq!(items[3].rel_path, "z.rs");
    }

    #[test]
    fn respects_max_items_cap() {
        let root = temp_dir();
        for i in 0..10 {
            write(&root, &format!("f{i}.rs"), "// TODO: item {i}\n");
        }
        let items = scan_workspace_todos(&root, 3);
        assert_eq!(items.len(), 3);
    }
}
