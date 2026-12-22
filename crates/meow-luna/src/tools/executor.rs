//! ToolExecutor constructor and `read_file` method.

use std::fs;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

use crate::agents::locks::LockError;
use crate::tools::types::{
    ExecutorError, ExecutorResult, READ_BYTE_BUDGET, ReadFileArgs, ToolExecutor, WorkspaceRoot,
};

impl ToolExecutor {
    /// Construct a new executor for the current workspace.
    pub fn new() -> ExecutorResult<Self> {
        Ok(Self {
            root: WorkspaceRoot::current()?,
            locks: crate::agents::locks::FileLockTable::shared(),
            watchdog: std::sync::Mutex::new(crate::control::watchdog::Watchdog::new()),
        })
    }

    /// Construct with an explicit workspace root (useful for tests).
    pub fn with_root(root: PathBuf) -> ExecutorResult<Self> {
        Ok(Self {
            root: WorkspaceRoot {
                root: root.canonicalize().unwrap_or(root),
            },
            locks: crate::agents::locks::FileLockTable::shared(),
            watchdog: std::sync::Mutex::new(crate::control::watchdog::Watchdog::new()),
        })
    }

    /// Return a copy of the canonical workspace root path.
    pub fn root_path(&self) -> PathBuf {
        self.root.root.clone()
    }

    // -----------------------------------------------------------------------
    // a. read_file — shared read lease, capped output
    // -----------------------------------------------------------------------

    /// Read a file within the workspace, acquiring a shared read lease.
    /// `start_line`/`end_line` are 1-based inclusive bounds; `None` means the
    /// whole file (capped at `READ_BYTE_BUDGET` bytes).
    pub fn read_file(&self, agent_id: u64, args: ReadFileArgs) -> ExecutorResult<String> {
        let canonical = self.root.canonicalize_and_guard(&args.path)?;

        // Acquire shared read lease.
        {
            let mut table = self.locks.lock().map_err(|e| ExecutorError::Io {
                path: canonical.to_string_lossy().to_string(),
                reason: e.to_string(),
            })?;
            table
                .acquire_read(agent_id, &canonical)
                .map_err(|e| match e {
                    LockError::ReadConflict {
                        holder_agent_id, ..
                    } => ExecutorError::LockConflict {
                        path: canonical.to_string_lossy().to_string(),
                        reason: format!("write lock held by agent {holder_agent_id}"),
                    },
                    _ => ExecutorError::Io {
                        path: canonical.to_string_lossy().to_string(),
                        reason: e.to_string(),
                    },
                })?;
        }

        let metadata = fs::metadata(&canonical).map_err(|e| ExecutorError::Io {
            path: canonical.to_string_lossy().to_string(),
            reason: e.to_string(),
        })?;
        if !metadata.is_file() {
            return Err(ExecutorError::NotAFile {
                path: canonical.to_string_lossy().to_string(),
            });
        }

        let file = fs::File::open(&canonical).map_err(|e| ExecutorError::Io {
            path: canonical.to_string_lossy().to_string(),
            reason: e.to_string(),
        })?;
        let reader = BufReader::new(file);

        let mut out = String::new();
        let mut bytes = 0usize;
        let mut line_idx = 0usize;
        for line in reader.lines() {
            line_idx += 1;
            if let Some(start) = args.start_line
                && line_idx < start
            {
                continue;
            }
            if let Some(end) = args.end_line
                && line_idx > end
            {
                break;
            }
            let line = line.map_err(|e| ExecutorError::Io {
                path: canonical.to_string_lossy().to_string(),
                reason: e.to_string(),
            })?;
            let line_bytes = line.len() + 1;
            if bytes + line_bytes > READ_BYTE_BUDGET {
                out.push_str("\n... (byte budget reached) ...\n");
                break;
            }
            out.push_str(&line);
            out.push('\n');
            bytes += line_bytes;
        }

        // Release the read lease.
        {
            let mut table = self.locks.lock().map_err(|e| ExecutorError::Io {
                path: canonical.to_string_lossy().to_string(),
                reason: e.to_string(),
            })?;
            let _ = table.release(agent_id, &canonical);
        }

        Ok(out)
    }
}
