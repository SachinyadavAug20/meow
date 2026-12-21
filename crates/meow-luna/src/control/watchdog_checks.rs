//! Pure check functions used by the watchdog.
//!
//!   a. Scope Guard — rejects edits outside the active node's `allowed_paths`.
//!   b. LOC Ceiling Guard — rejects edits pushing any `.rs` file over the limit.
//!   c. Placeholder / Slop Guard — flags `TODO!()`, `unimplemented!()`, etc.
//!   d. Churn / `sed`-Loop Circuit Breaker — tracks content hashes per file.
//!
//! Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use std::hash::{Hash, Hasher};
use std::path::Path;

use crate::control::control_error::{ControlError, ControlResult};
use crate::control::plan_graph::PlanNode;

/// Default LOC ceiling for any single `.rs` file.
pub const DEFAULT_LOC_LIMIT: usize = 300;

/// Maximum consecutive edits to the same file without a passing verification
/// command before the circuit breaker trips.
pub const MAX_CONSECUTIVE_EDITS: usize = 4;

/// Per-file edit trace for the churn circuit breaker.
#[derive(Debug, Clone, Default)]
pub struct EditTrace {
    /// Hash of the last accepted content for this file.
    pub last_hash: Option<u64>,
    /// Number of consecutive edits to this file since last verification pass.
    pub consecutive_edits: usize,
}

/// a. Scope Guard.
pub fn check_scope(node: &PlanNode, path: &str) -> ControlResult<()> {
    if !node.is_path_allowed(path) {
        return Err(ControlError::OutOfScope {
            path: path.to_string(),
            node_id: node.id.clone(),
        });
    }
    Ok(())
}

/// b. LOC Ceiling Guard.
pub fn check_loc(path: &str, content: &str) -> ControlResult<()> {
    if Path::new(path).extension().and_then(|e| e.to_str()) != Some("rs") {
        return Ok(());
    }
    let lines = content.lines().count();
    if lines > DEFAULT_LOC_LIMIT {
        return Err(ControlError::LocCeilingExceeded {
            path: path.to_string(),
            lines,
            limit: DEFAULT_LOC_LIMIT,
        });
    }
    Ok(())
}

/// c. Placeholder / Slop Guard.
pub fn check_slop(path: &str, content: &str) -> ControlResult<()> {
    let markers = [
        ("TODO!()", "unimplemented macro"),
        ("unimplemented!()", "unimplemented macro"),
        ("todo!()", "unimplemented macro"),
        ("unreachable!()", "unreachable macro"),
        ("// ... rest of code", "truncated stub body"),
    ];
    for (marker, reason) in &markers {
        if content.contains(marker) {
            return Err(ControlError::SlopDetected {
                path: path.to_string(),
                reason: reason.to_string(),
            });
        }
    }
    // Empty stub body: a function `fn name() {}` with nothing inside.
    let trimmed = content.trim();
    if trimmed.starts_with("fn ") && trimmed.ends_with("{}") && trimmed.len() < 60 {
        return Err(ControlError::SlopDetected {
            path: path.to_string(),
            reason: "empty stub function body".to_string(),
        });
    }
    Ok(())
}

/// Hash file content for the churn circuit breaker.
pub fn hash_content(content: &str) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    content.hash(&mut hasher);
    hasher.finish()
}

/// d. Churn / `sed`-Loop Circuit Breaker.
///
/// Registers an edit to `path` with `new_content`. Returns an error if the
/// circuit breaker trips (repeated content hash or too many consecutive edits
/// without verification). On success, updates `trace`.
pub fn check_churn(
    traces: &mut std::collections::HashMap<String, EditTrace>,
    path: &str,
    new_content: &str,
) -> ControlResult<()> {
    let hash = hash_content(new_content);
    let trace = traces.entry(path.to_string()).or_default();

    if trace.last_hash == Some(hash) {
        return Err(ControlError::EditLoopDetected {
            path: path.to_string(),
        });
    }

    trace.consecutive_edits += 1;
    if trace.consecutive_edits > MAX_CONSECUTIVE_EDITS {
        return Err(ControlError::EditLoopDetected {
            path: path.to_string(),
        });
    }

    trace.last_hash = Some(hash);
    Ok(())
}

/// Reset the churn counter for every file `node` is allowed to touch, called
/// when its verification command passes.
pub fn verification_passed_for(
    traces: &mut std::collections::HashMap<String, EditTrace>,
    node: &PlanNode,
) {
    for path in &node.allowed_paths {
        if let Some(trace) = traces.get_mut(path) {
            trace.consecutive_edits = 0;
        }
    }
}
