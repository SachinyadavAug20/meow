use crate::Buffer;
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
        let dir = path.parent().unwrap_or(std::path::Path::new(""));
        let temp_name = format!(
            ".meow-tmp-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        );
        let temp_path = dir.join(temp_name);

        {
            let mut file = std::fs::File::create(&temp_path)?;
            use std::io::Write;
            file.write_all(content.as_bytes())?;
            file.sync_all()?;
        }

        // Preserve existing permissions if target exists
        if let Ok(metadata) = std::fs::metadata(path) {
            let _ = std::fs::set_permissions(&temp_path, metadata.permissions());
        }

        std::fs::rename(&temp_path, path)
    }
}
