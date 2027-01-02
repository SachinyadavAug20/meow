use crate::Buffer;
use crate::fs_atomic::write_atomic;
use crate::whitespace::trim_trailing_spaces_preserving_newlines;
use std::path::PathBuf;

impl Buffer {
    pub fn save(&mut self) -> Result<(), std::io::Error> {
        let Some(path) = &self.path else {
            return Err(std::io::Error::other("buffer has no path; use save_as"));
        };
        Self::write_atomic(path, &self.rope.to_string())?;
        self.dirty = false;
        self.saved_revision = self.revision;
        self.disk_mtime = std::fs::metadata(path).ok().and_then(|m| m.modified().ok());
        self.disk_len = std::fs::metadata(path).ok().map(|m| m.len());
        Ok(())
    }

    /// Trim trailing ASCII spaces/tabs from every line of the buffer's text,
    /// preserving line endings and leading indentation. Marks the buffer dirty
    /// if anything changed. Markdown files are NOT trimmed here — callers
    /// must skip Markdown because two trailing spaces are a hard line break.
    pub fn trim_trailing_whitespace(&mut self) {
        let current = self.rope.to_string();
        let trimmed = trim_trailing_spaces_preserving_newlines(&current);
        if trimmed != current {
            self.begin_transaction();
            // Replace the entire content via replace_range so the edit is
            // recorded atomically and can be undone in one step.
            let total = self.rope.len_chars();
            self.replace_range(0, total, &trimmed);
            self.commit_transaction();
            // Mark dirty via the revision/saved_revision mechanism.
            self.dirty = true;
        }
    }

    pub fn save_as(&mut self, path: PathBuf) -> Result<(), std::io::Error> {
        Self::write_atomic(&path, &self.rope.to_string())?;
        self.path = Some(path.clone());
        self.language = crate::Language::from_path(&path);
        self.dirty = false;
        self.saved_revision = self.revision;
        self.disk_mtime = std::fs::metadata(&path)
            .ok()
            .and_then(|m| m.modified().ok());
        self.disk_len = std::fs::metadata(&path).ok().map(|m| m.len());
        Ok(())
    }

    /// Write content atomically: write to a temp file in the same directory,
    /// then rename over the target.
    fn write_atomic(path: &std::path::Path, content: &str) -> Result<(), std::io::Error> {
        write_atomic(path, content.as_bytes())
    }
}
