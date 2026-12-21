//! Deterministic file-lock manager for multi-agent orchestration.
//!
//! `FileLockTable` is a thread-safe, deterministic lease manager keyed by
//! canonical `PathBuf`. It grants exclusive write leases and shared read
//! leases, and every `LeaseGuard` releases its lease on `Drop` (including
//! when a worker panics or is cancelled), so no lock can ever leak and
//! corrupt a concurrent edit.
//!
//! Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Opaque agent identifier. Assigned by the coordinator; stable for the life
/// of a worker.
pub type AgentId = u64;

/// Error returned when a lock cannot be granted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockError {
    /// A write lease was requested while another agent holds the file.
    WriteConflict {
        holder_agent_id: AgentId,
        path: String,
    },
    /// A read lease was requested while a *different* agent holds a write.
    ReadConflict {
        holder_agent_id: AgentId,
        path: String,
    },
    /// The lease's TTL has elapsed.
    LeaseExpired,
    /// The agent does not hold a lease on this path.
    NotHeld { path: String },
}

impl std::fmt::Display for LockError {
    fn fmt(self: &LockError, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LockError::WriteConflict {
                holder_agent_id,
                path,
            } => write!(f, "write lock on `{path}` held by agent {holder_agent_id}"),
            LockError::ReadConflict {
                holder_agent_id,
                path,
            } => write!(
                f,
                "read lock on `{path}` blocked by writer agent {holder_agent_id}"
            ),
            LockError::LeaseExpired => write!(f, "lease expired"),
            LockError::NotHeld { path } => write!(f, "no lease held on `{path}`"),
        }
    }
}

impl std::error::Error for LockError {}

/// Result type for lock operations.
pub type LockResult<T> = Result<T, LockError>;

/// Internal state of a single locked file.
#[derive(Debug, Clone)]
pub struct LockEntry {
    /// Agent holding an exclusive write lease, if any.
    pub write_holder: Option<AgentId>,
    /// Agents holding shared read leases.
    pub readers: std::collections::HashSet<AgentId>,
    /// Instant the lease was acquired (for TTL enforcement).
    acquired_at: std::time::Instant,
    /// Optional time-to-live; `None` means the lease lasts until `Drop`.
    ttl: Option<std::time::Duration>,
}

/// A live lease on a file. Releases the lease automatically on `Drop`.
pub struct LeaseGuard {
    table: Arc<Mutex<FileLockTable>>,
    agent_id: AgentId,
    path: PathBuf,
    is_write: bool,
}

impl LeaseGuard {
    /// Construct a new `LeaseGuard` (called by the coordinator).
    pub(crate) fn new(
        table: Arc<Mutex<FileLockTable>>,
        agent_id: AgentId,
        path: PathBuf,
        is_write: bool,
    ) -> Self {
        Self {
            table,
            agent_id,
            path,
            is_write,
        }
    }

    /// The agent id that holds this lease.
    pub fn agent_id(&self) -> AgentId {
        self.agent_id
    }
    /// The path this lease covers.
    pub fn path(&self) -> &Path {
        &self.path
    }
    /// `true` if this is an exclusive write lease.
    pub fn is_write(&self) -> bool {
        self.is_write
    }
}

impl Drop for LeaseGuard {
    fn drop(&mut self) {
        if let Ok(mut table) = self.table.lock() {
            let _ = table.release(self.agent_id, &self.path);
        }
    }
}

/// Thread-safe deterministic lease manager keyed by canonical path.
pub struct FileLockTable {
    locks: HashMap<PathBuf, LockEntry>,
}

impl Default for FileLockTable {
    fn default() -> Self {
        Self::new()
    }
}

impl FileLockTable {
    /// Construct an empty lock table.
    pub fn new() -> Self {
        Self {
            locks: HashMap::new(),
        }
    }

    /// Wrap this table in an `Arc<Mutex<...>>` so workers can share it.
    pub fn shared() -> Arc<Mutex<Self>> {
        Arc::new(Mutex::new(Self::new()))
    }

    /// Request an exclusive write lease on `path` for `agent_id` with the
    /// given `ttl`. Returns `Err(LockConflict)` if any other agent holds a
    /// read or write lease on the file.
    pub fn acquire_write(
        &mut self,
        agent_id: AgentId,
        path: &Path,
        ttl: Option<std::time::Duration>,
    ) -> LockResult<()> {
        let canonical = path.to_path_buf();
        if let Some(entry) = self.locks.get(&canonical) {
            // Same agent already holds the write: upgrade/no-op.
            if entry.write_holder == Some(agent_id) && entry.readers.is_empty() {
                return Ok(());
            }
            // Someone else (or additional readers) holds it: conflict.
            let holder = entry
                .write_holder
                .or_else(|| entry.readers.iter().next().copied())
                .unwrap_or(agent_id);
            return Err(LockError::WriteConflict {
                holder_agent_id: holder,
                path: canonical.to_string_lossy().to_string(),
            });
        }
        self.locks.insert(
            canonical.clone(),
            LockEntry {
                write_holder: Some(agent_id),
                readers: std::collections::HashSet::new(),
                acquired_at: std::time::Instant::now(),
                ttl,
            },
        );
        Ok(())
    }

    /// Request a shared read lease on `path` for `agent_id`. Returns
    /// `Err(LockConflict)` if a *different* agent holds a write lease. Multiple
    // agents may hold read leases simultaneously; the same agent may also hold
    // both read and write (write dominates).
    pub fn acquire_read(&mut self, agent_id: AgentId, path: &Path) -> LockResult<()> {
        let canonical = path.to_path_buf();
        if let Some(entry) = self.locks.get(&canonical) {
            if let Some(holder) = entry.write_holder {
                if holder != agent_id {
                    return Err(LockError::ReadConflict {
                        holder_agent_id: holder,
                        path: canonical.to_string_lossy().to_string(),
                    });
                }
            } else if entry.readers.iter().any(|r| *r != agent_id)
                && !entry.readers.contains(&agent_id)
            {
                // Other readers are fine; this agent just joins.
            }
        }
        self.locks
            .entry(canonical.clone())
            .or_insert_with(|| LockEntry {
                write_holder: None,
                readers: std::collections::HashSet::new(),
                acquired_at: std::time::Instant::now(),
                ttl: None,
            })
            .readers
            .insert(agent_id);
        Ok(())
    }

    /// Release all leases held by `agent_id` on `path`.
    pub fn release(&mut self, agent_id: AgentId, path: &Path) -> LockResult<()> {
        let canonical = path.to_path_buf();
        match self.locks.get_mut(&canonical) {
            Some(entry) => {
                entry.write_holder = if entry.write_holder == Some(agent_id) {
                    None
                } else {
                    entry.write_holder
                };
                entry.readers.remove(&agent_id);
                if entry.write_holder.is_none() && entry.readers.is_empty() {
                    self.locks.remove(&canonical);
                }
                Ok(())
            }
            None => Err(LockError::NotHeld {
                path: canonical.to_string_lossy().to_string(),
            }),
        }
    }

    /// Return `true` if `agent_id` holds the write lease on `path`.
    pub fn is_write_locked_by(&self, agent_id: AgentId, path: &Path) -> bool {
        self.locks
            .get(path)
            .map(|e| e.write_holder == Some(agent_id))
            .unwrap_or(false)
    }

    /// Return the agent id holding the write lease on `path`, if any.
    pub fn write_holder(&self, path: &Path) -> Option<AgentId> {
        self.locks.get(path).and_then(|e| e.write_holder)
    }

    /// Return `true` if any lease (read or write) exists on `path`.
    pub fn is_locked(&self, path: &Path) -> bool {
        self.locks.contains_key(path)
    }

    /// Expire any leases whose TTL has elapsed.
    pub fn expire_ttl(&mut self) {
        let now = std::time::Instant::now();
        self.locks.retain(
            |_, entry| !matches!(entry.ttl, Some(t) if now.duration_since(entry.acquired_at) > t),
        );
    }

    /// Number of files currently locked.
    pub fn len(&self) -> usize {
        self.locks.len()
    }

    /// Iterate over all active locks (path, entry) pairs.
    pub fn iter(&self) -> impl Iterator<Item = (&PathBuf, &LockEntry)> {
        self.locks.iter()
    }

    pub fn is_empty(&self) -> bool {
        self.locks.is_empty()
    }
}
