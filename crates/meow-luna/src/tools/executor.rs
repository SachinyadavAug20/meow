//! ToolExecutor constructor and `read_file` method.

use std::fs;
use std::io::{BufRead, BufReader, Read, Seek, SeekFrom};
use std::path::PathBuf;

use crate::agents::locks::LockError;
use crate::tools::types::{
    ExecutorError, ExecutorResult, READ_BYTE_BUDGET, ReadFileArgs, ToolExecutor, WorkspaceRoot,
};

/// RAII guard for a shared read lease. Releases the lease on drop so early
/// `?` returns can never leak the lock and wedge `propose_file_edit`.
struct ReadLease {
    locks: std::sync::Arc<std::sync::Mutex<crate::agents::locks::FileLockTable>>,
    agent_id: u64,
    path: PathBuf,
}

impl Drop for ReadLease {
    fn drop(&mut self) {
        if let Ok(mut table) = self.locks.lock() {
            let _ = table.release(self.agent_id, &self.path);
        }
    }
}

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

    /// Acquire a shared read lease for `path`. The returned guard releases the
    /// lease when dropped.
    fn acquire_read_lease(
        &self,
        agent_id: u64,
        canonical: &std::path::Path,
    ) -> ExecutorResult<ReadLease> {
        let mut table = self.locks.lock().map_err(|e| ExecutorError::Io {
            path: canonical.to_string_lossy().to_string(),
            reason: e.to_string(),
        })?;
        table
            .acquire_read(agent_id, canonical)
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
        Ok(ReadLease {
            locks: self.locks.clone(),
            agent_id,
            path: canonical.to_path_buf(),
        })
    }

    // -----------------------------------------------------------------------
    // a. read_file — shared read lease, capped output
    // -----------------------------------------------------------------------

    /// Read a file within the workspace, acquiring a shared read lease.
    /// `start_line`/`end_line` are 1-based inclusive bounds; `None` means the
    /// whole file (capped at `READ_BYTE_BUDGET` bytes).
    ///
    /// Binary files (NUL byte or invalid UTF-8 in the first 8 KB) are rejected
    /// with a clean error. Returned lines are prefixed with their 1-based line
    /// number (`{:>4}| `) so the model can reference exact line ranges.
    pub fn read_file(&self, agent_id: u64, args: ReadFileArgs) -> ExecutorResult<String> {
        let canonical = self.root.canonicalize_and_guard(&args.path)?;

        // RAII read lease: released automatically on every early return.
        let _lease = self.acquire_read_lease(agent_id, &canonical)?;

        let metadata = fs::metadata(&canonical).map_err(|e| ExecutorError::Io {
            path: canonical.to_string_lossy().to_string(),
            reason: e.to_string(),
        })?;
        if !metadata.is_file() {
            return Err(ExecutorError::NotAFile {
                path: canonical.to_string_lossy().to_string(),
            });
        }

        let mut file = fs::File::open(&canonical).map_err(|e| ExecutorError::Io {
            path: canonical.to_string_lossy().to_string(),
            reason: e.to_string(),
        })?;

        // Binary sniff: inspect the first 8 KB for a NUL byte or invalid UTF-8.
        let mut sniff = [0u8; 8192];
        let n = file.read(&mut sniff).map_err(|e| ExecutorError::Io {
            path: canonical.to_string_lossy().to_string(),
            reason: e.to_string(),
        })?;
        let is_binary = sniff[..n].contains(&0) || std::str::from_utf8(&sniff[..n]).is_err();
        if is_binary {
            return Err(ExecutorError::BinaryFile {
                path: canonical.to_string_lossy().to_string(),
            });
        }
        file.seek(SeekFrom::Start(0))
            .map_err(|e| ExecutorError::Io {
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
                out.push_str(&format!(
                    "\n{:>4}| ... (byte budget reached) ...\n",
                    line_idx
                ));
                break;
            }
            out.push_str(&format!("{:>4}| {}\n", line_idx, line));
            bytes += line_bytes;
        }

        Ok(out)
    }
}
