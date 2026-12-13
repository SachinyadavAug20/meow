use crate::{BufferId, Position};
use ropey::Rope;
use std::path::PathBuf;

/// Detected language of a buffer, used for syntax highlighting and indentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    PlainText,
    Rust,
    Toml,
    TypeScript,
    JavaScript,
    Python,
    Go,
    Json,
    Markdown,
}

impl Language {
    /// Detect language from a file path (extension or filename).
    pub fn from_path(path: &std::path::Path) -> Self {
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        match ext {
            "rs" => Language::Rust,
            "toml" => Language::Toml,
            "ts" | "tsx" => Language::TypeScript,
            "js" | "jsx" | "mjs" | "cjs" => Language::JavaScript,
            "py" => Language::Python,
            "go" => Language::Go,
            "json" => Language::Json,
            "md" | "markdown" => Language::Markdown,
            _ => {
                // Check special filenames
                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                    match name {
                        "Cargo.toml" | "Cargo.lock" => Language::Toml,
                        "package.json" | "tsconfig.json" => Language::Json,
                        _ => Language::PlainText,
                    }
                } else {
                    Language::PlainText
                }
            }
        }
    }
}

/// A text buffer backed by `ropey::Rope`, with undo/redo history.
///
/// All positions are UTF-8 character-based (not byte-based).
pub struct Buffer {
    pub id: BufferId,
    pub path: Option<PathBuf>,
    pub language: Language,
    pub rope: Rope,
    pub dirty: bool,
    pub cursor: Position,
    pub undo_stack: UndoStack,
    pub redo_stack: UndoStack,
}

/// A single undoable edit record.
#[derive(Debug, Clone)]
pub struct EditRecord {
    /// The byte range in the document that was replaced.
    pub char_start: usize,
    pub char_end: usize,
    /// The text that was inserted (if any).
    pub inserted: String,
    /// The text that was removed (if any).
    pub removed: String,
    /// The cursor position after the edit.
    pub cursor: Position,
}

#[derive(Debug, Clone, Default)]
pub struct UndoStack(Vec<EditRecord>);

impl UndoStack {
    fn push(&mut self, record: EditRecord) {
        self.0.push(record);
    }

    fn pop(&mut self) -> Option<EditRecord> {
        self.0.pop()
    }

    fn clear(&mut self) {
        self.0.clear();
    }
}

impl Buffer {
    /// Create an empty scratch buffer.
    pub fn empty() -> Self {
        Self {
            id: BufferId::next(),
            path: None,
            language: Language::PlainText,
            rope: Rope::new(),
            dirty: false,
            cursor: Position::origin(),
            undo_stack: UndoStack::default(),
            redo_stack: UndoStack::default(),
        }
    }

    /// Create a buffer from a file path, reading its contents.
    pub fn from_file(path: &std::path::Path) -> Result<Self, std::io::Error> {
        let rope = Rope::from_reader(std::fs::File::open(path)?)
            .map_err(|e| std::io::Error::other(format!("rope error: {e}")))?;
        let language = Language::from_path(path);
        Ok(Self {
            id: BufferId::next(),
            path: Some(path.to_path_buf()),
            language,
            rope,
            dirty: false,
            cursor: Position::origin(),
            undo_stack: UndoStack::default(),
            redo_stack: UndoStack::default(),
        })
    }

    pub fn title(&self) -> &str {
        self.path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("scratch")
    }

    pub fn line_count(&self) -> usize {
        self.rope.len_lines()
    }

    pub fn line_str(&self, line: usize) -> Option<String> {
        if line < self.line_count() {
            Some(self.rope.line(line).to_string())
        } else {
            None
        }
    }

    /// Returns the character length of `line` (excluding trailing newline).
    pub fn line_len(&self, line: usize) -> Option<usize> {
        if line < self.line_count() {
            let line_str = self.rope.line(line);
            Some(line_str.chars().count())
        } else {
            None
        }
    }

    /// Convert a `Position` to a rope char index.
    pub fn pos_to_char(&self, pos: Position) -> usize {
        let clamped = self.clamp_pos(pos, false);
        self.rope.line_to_char(clamped.line) + clamped.col
    }

    /// Convert a rope char index to a `Position`.
    pub fn char_to_pos(&self, char_idx: usize) -> Position {
        let char_idx = char_idx.min(self.rope.len_chars());
        let line = self.rope.char_to_line(char_idx);
        let line_start = self.rope.line_to_char(line);
        let col = char_idx - line_start;
        Position { line, col }
    }

    /// Clamp a position to valid document bounds.
    ///
    /// If `inclusive_eol` is true, `col` may equal `line_len(line)` (end of line).
    /// Otherwise, `col` is clamped to `line_len(line).saturating_sub(1)` (last char).
    pub fn clamp_pos(&self, mut pos: Position, inclusive_eol: bool) -> Position {
        let line_count = self.line_count();
        if line_count == 0 {
            return Position { line: 0, col: 0 };
        }
        pos.line = pos.line.min(line_count - 1);
        let line_len = self.line_len(pos.line).unwrap_or(0);
        let max_col = if inclusive_eol {
            line_len
        } else {
            line_len.saturating_sub(1)
        };
        pos.col = pos.col.min(max_col);
        pos
    }

    /// Insert a character at `pos`, moving the cursor after it.
    pub fn insert_char(&mut self, pos: Position, ch: char) -> Position {
        let char_idx = self.pos_to_char(pos);
        self.rope.insert_char(char_idx, ch);
        self.dirty = true;
        self.cursor = self.char_to_pos(char_idx + 1);
        self.push_edit(EditRecord {
            char_start: char_idx,
            char_end: char_idx,
            inserted: ch.to_string(),
            removed: String::new(),
            cursor: self.cursor,
        });
        self.cursor
    }

    /// Insert a string at `pos`, moving the cursor after it.
    pub fn insert_str(&mut self, pos: Position, s: &str) -> Position {
        let char_idx = self.pos_to_char(pos);
        self.rope.insert(char_idx, s);
        self.dirty = true;
        let end = char_idx + s.chars().count();
        self.cursor = self.char_to_pos(end);
        self.push_edit(EditRecord {
            char_start: char_idx,
            char_end: char_idx,
            inserted: s.to_string(),
            removed: String::new(),
            cursor: self.cursor,
        });
        self.cursor
    }

    /// Delete characters in `char_start..char_end`.
    pub fn delete_range(&mut self, char_start: usize, char_end: usize) -> Position {
        let char_start = char_start.min(self.rope.len_chars());
        let char_end = char_end.min(self.rope.len_chars());
        if char_start >= char_end {
            self.cursor = self.char_to_pos(char_start);
            return self.cursor;
        }
        let removed: String = self
            .rope
            .get_slice(char_start..char_end)
            .map_or(String::new(), |s| s.to_string());
        self.rope.remove(char_start..char_end);
        self.dirty = true;
        self.cursor = self.char_to_pos(char_start);
        self.push_edit(EditRecord {
            char_start,
            char_end,
            inserted: String::new(),
            removed,
            cursor: self.cursor,
        });
        self.cursor
    }

    /// Replace `char_start..char_end` with `s`.
    pub fn replace_range(&mut self, char_start: usize, char_end: usize, s: &str) -> Position {
        let char_start = char_start.min(self.rope.len_chars());
        let char_end = char_end.min(self.rope.len_chars());
        let removed: String = if char_start < char_end {
            self.rope
                .get_slice(char_start..char_end)
                .map_or(String::new(), |s| s.to_string())
        } else {
            String::new()
        };
        self.rope.remove(char_start..char_end);
        self.rope.insert(char_start, s);
        self.dirty = true;
        let end = char_start + s.chars().count();
        self.cursor = self.char_to_pos(end);
        self.push_edit(EditRecord {
            char_start,
            char_end,
            inserted: s.to_string(),
            removed,
            cursor: self.cursor,
        });
        self.cursor
    }

    /// Undo the last edit, returning the new cursor position if any.
    pub fn undo(&mut self) -> Option<Position> {
        let record = self.undo_stack.pop()?;
        // Apply the inverse: re-insert removed text, remove inserted text.
        let char_start = record.char_start;
        // First remove inserted text (which was inserted at char_start)
        if !record.inserted.is_empty() {
            let inserted_len = record.inserted.chars().count();
            self.rope.remove(char_start..char_start + inserted_len);
        }
        // Then insert removed text at char_start
        if !record.removed.is_empty() {
            self.rope.insert(char_start, &record.removed);
        }
        self.redo_stack.push(record);
        self.dirty = true;
        self.cursor = self.char_to_pos(char_start);
        Some(self.cursor)
    }

    /// Redo the last undone edit.
    pub fn redo(&mut self) -> Option<Position> {
        let record = self.redo_stack.pop()?;
        let char_start = record.char_start;
        let removed_len = record.removed.chars().count();
        let inserted_len = record.inserted.chars().count();
        self.rope.remove(char_start..char_start + removed_len);
        self.rope.insert(char_start, &record.inserted);
        self.undo_stack.push(record);
        self.dirty = true;
        self.cursor = self.char_to_pos(char_start + inserted_len);
        Some(self.cursor)
    }

    pub fn cursor_position(&self) -> Position {
        self.cursor
    }

    pub fn len_chars(&self) -> usize {
        self.rope.len_chars()
    }

    pub fn save(&mut self) -> Result<(), std::io::Error> {
        match &self.path {
            Some(path) => {
                let mut file = std::fs::File::create(path)?;
                use std::io::Write;
                file.write_all(self.rope.to_string().as_bytes())?;
                self.dirty = false;
                Ok(())
            }
            None => Err(std::io::Error::other("buffer has no path; use save_as")),
        }
    }

    pub fn save_as(&mut self, path: PathBuf) -> Result<(), std::io::Error> {
        let mut file = std::fs::File::create(&path)?;
        use std::io::Write;
        file.write_all(self.rope.to_string().as_bytes())?;
        self.path = Some(path);
        self.dirty = false;
        Ok(())
    }

    fn push_edit(&mut self, record: EditRecord) {
        self.undo_stack.push(record);
        self.redo_stack.clear();
    }
}

impl Default for Buffer {
    fn default() -> Self {
        Self::empty()
    }
}
