use crate::Buffer;
use std::path::PathBuf;

impl Buffer {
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

    pub(crate) fn push_edit(&mut self, record: crate::undo::EditRecord) {
        self.undo_stack.push(record);
        self.redo_stack.clear();
    }
}
