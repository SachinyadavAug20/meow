//! Shared types for the [`crate::tools`] executor.
//!
//! Error types, the workspace root guard, tool argument structs, and result
//! types used across the tool modules.

use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::agents::locks::FileLockTable;
use crate::control::watchdog::Watchdog;

/// Maximum bytes to return from a single `read_file` call.
pub const READ_BYTE_BUDGET: usize = 64 * 1024;
/// Maximum number of directory entries `list_dir` returns.
pub const LIST_DIR_CAP: usize = 500;
/// Maximum number of `search_workspace` matches returned.
pub const SEARCH_MATCH_CAP: usize = 100;
/// Default timeout for `run_verification`.
pub const DEFAULT_VERIFY_TIMEOUT: Duration = Duration::from_secs(120);

/// Error returned by the scoped tool executor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExecutorError {
    /// The requested path escapes the workspace root (traversal or symlink).
    PathEscape { path: String },
    /// The path does not exist or is not a file.
    NotFound { path: String },
    /// The path is not a regular file (e.g. a directory).
    NotAFile { path: String },
    /// A lock conflict on the target path.
    LockConflict { path: String, reason: String },
    /// The target file is binary and was skipped.
    BinaryFile { path: String },
    /// `apply_pending_diff` detected that the file on disk changed since the
    /// diff was proposed (dirty-file conflict).
    EditConflict { path: String, reason: String },
    /// The watchdog rejected the proposed edit.
    WatchdogRejected { path: String, verdict: String },
    /// I/O error.
    Io { path: String, reason: String },
    /// Verification command failed.
    CommandFailed {
        exit_code: Option<i32>,
        stderr: String,
    },
    /// Verification timed out.
    CommandTimedOut,
}

impl std::fmt::Display for ExecutorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ExecutorError::PathEscape { path } => {
                write!(f, "path escapes workspace root: {path}")
            }
            ExecutorError::NotFound { path } => write!(f, "not found: {path}"),
            ExecutorError::NotAFile { path } => write!(f, "not a regular file: {path}"),
            ExecutorError::LockConflict { path, reason } => {
                write!(f, "lock conflict on `{path}`: {reason}")
            }
            ExecutorError::BinaryFile { path } => {
                write!(f, "binary file skipped: `{path}`")
            }
            ExecutorError::EditConflict { path, reason } => {
                write!(f, "edit conflict on `{path}`: {reason}")
            }
            ExecutorError::WatchdogRejected { path, verdict } => {
                write!(f, "watchdog rejected edit to `{path}`: {verdict}")
            }
            ExecutorError::Io { path, reason } => {
                write!(f, "io error on `{path}`: {reason}")
            }
            ExecutorError::CommandFailed { exit_code, stderr } => {
                write!(
                    f,
                    "verification command failed (exit {:?}): {stderr}",
                    exit_code
                )
            }
            ExecutorError::CommandTimedOut => write!(f, "verification command timed out"),
        }
    }
}

impl std::error::Error for ExecutorError {}

/// Result type for tool executor operations.
pub type ExecutorResult<T> = Result<T, ExecutorError>;

/// Canonicalized workspace root. All tool paths are resolved against this.
#[derive(Debug, Clone)]
pub struct WorkspaceRoot {
    /// Canonical absolute path of the workspace root.
    pub root: PathBuf,
}

impl WorkspaceRoot {
    /// Resolve the workspace root from the current directory.
    pub fn current() -> ExecutorResult<Self> {
        let root = std::env::current_dir()
            .map_err(|e| ExecutorError::Io {
                path: "<cwd>".to_string(),
                reason: e.to_string(),
            })?
            .canonicalize()
            .map_err(|e| ExecutorError::Io {
                path: "<cwd>".to_string(),
                reason: e.to_string(),
            })?;
        Ok(Self { root })
    }

    /// Canonicalize `path` and verify it is contained within the workspace root.
    /// Rejects `../` traversal and symlinks that resolve outside the root.
    ///
    /// When `path` does not yet exist (a new file), walks up to the nearest
    /// existing ancestor, canonicalizes it, and appends the remaining
    /// components — so creating `src/new_mod/foo.rs` works while `..` escapes
    /// are still rejected.
    pub fn canonicalize_and_guard(&self, path: &Path) -> ExecutorResult<PathBuf> {
        let full = if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.root.join(path)
        };

        let canonical = match full.canonicalize() {
            Ok(c) => c,
            Err(_) => {
                // Path does not exist yet: walk up to the nearest existing
                // ancestor, canonicalize it, and append the remaining
                // components. `..` in the remaining components is rejected.
                let ancestor =
                    Self::nearest_existing_ancestor(&full, &self.root).ok_or_else(|| {
                        ExecutorError::NotFound {
                            path: path.to_string_lossy().to_string(),
                        }
                    })?;
                let ancestor_canonical =
                    ancestor.canonicalize().map_err(|e| ExecutorError::Io {
                        path: path.to_string_lossy().to_string(),
                        reason: e.to_string(),
                    })?;
                let rel = full.strip_prefix(&ancestor).unwrap_or(&full);
                for comp in rel.components() {
                    if matches!(comp, Component::ParentDir) {
                        return Err(ExecutorError::PathEscape {
                            path: path.to_string_lossy().to_string(),
                        });
                    }
                }
                ancestor_canonical.join(rel)
            }
        };

        // Reject workspace escape: canonical must start with root.
        if !canonical.starts_with(&self.root) {
            return Err(ExecutorError::PathEscape {
                path: path.to_string_lossy().to_string(),
            });
        }
        Ok(canonical)
    }

    /// Walk up from `full` to the nearest existing ancestor that is still
    /// within `root`. Returns `None` if no such ancestor exists (the path
    /// escapes the workspace).
    fn nearest_existing_ancestor(full: &Path, root: &Path) -> Option<PathBuf> {
        let mut cur = full.to_path_buf();
        loop {
            if cur.exists() && cur.starts_with(root) {
                return Some(cur);
            }
            if !cur.starts_with(root) {
                return None;
            }
            match cur.parent() {
                Some(p) if p != cur => cur = p.to_path_buf(),
                _ => break,
            }
        }
        root.exists().then_some(root.to_path_buf())
    }

    /// Return a path relative to the workspace root, if possible.
    pub fn relativize(&self, path: &Path) -> PathBuf {
        path.strip_prefix(&self.root).unwrap_or(path).to_path_buf()
    }
}

/// A scoped tool available to Luna agents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolName {
    ReadFile,
    ListDir,
    SearchWorkspace,
    ProposeFileEdit,
    RunVerification,
}

impl std::fmt::Display for ToolName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ToolName::ReadFile => write!(f, "read_file"),
            ToolName::ListDir => write!(f, "list_dir"),
            ToolName::SearchWorkspace => write!(f, "search_workspace"),
            ToolName::ProposeFileEdit => write!(f, "propose_file_edit"),
            ToolName::RunVerification => write!(f, "run_verification"),
        }
    }
}

/// Arguments for `read_file`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ReadFileArgs {
    pub path: PathBuf,
    pub start_line: Option<usize>,
    pub end_line: Option<usize>,
}

/// Arguments for `list_dir`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ListDirArgs {
    pub path: PathBuf,
}

/// Arguments for `search_workspace`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SearchWorkspaceArgs {
    pub query: String,
}

/// Arguments for `propose_file_edit`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProposeFileEditArgs {
    pub path: PathBuf,
    /// Full replacement content (write the whole file). Mutually exclusive
    /// with `old_str`/`new_str`.
    pub new_content: String,
    /// Search-and-replace mode: the exact single substring to replace.
    /// Only one match is allowed; if zero or >1 matches are found the edit is
    /// rejected so the model never rewrites a whole file blindly.
    pub old_str: Option<String>,
    /// Replacement text for `old_str`.
    pub new_str: Option<String>,
    pub node_id: Option<String>,
}

/// Arguments for `run_verification`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RunVerificationArgs {
    pub cmd: String,
    pub timeout_secs: Option<u64>,
}

/// A pending unified diff produced by `propose_file_edit`, awaiting user
/// approval before being applied to disk.
#[derive(Debug, Clone)]
pub struct PendingDiff {
    /// Canonical workspace-relative path of the target file.
    pub path: PathBuf,
    /// Original file content (before the edit).
    pub old_content: String,
    /// Proposed new content (after the edit).
    pub new_content: String,
    /// Rendered unified diff, ready for display in the UI.
    pub diff: String,
    /// The node id that proposed this edit (if part of a plan).
    pub node_id: Option<String>,
}

/// Outcome of a verification command run.
#[derive(Debug, Clone)]
pub struct VerificationOutcome {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub passed: bool,
    pub timed_out: bool,
}

/// The scoped tool executor. Holds the workspace root, shared lock table, and
/// watchdog state. Fields are `pub(crate)` so sibling tool modules can
/// implement methods on `ToolExecutor` without exposing internals publicly.
pub struct ToolExecutor {
    pub(crate) root: WorkspaceRoot,
    pub(crate) locks: Arc<Mutex<FileLockTable>>,
    pub(crate) watchdog: Mutex<Watchdog>,
}
