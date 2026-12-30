//! `meow-luna` tools: deterministic, sandboxed operations callable by Luna
//! agents during the `Executing` phase.
//!
//! Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

pub mod diff;
#[cfg(test)]
mod diff_tests;
pub mod edit_ops;
pub mod executor;
pub mod fs_ops;
pub mod hunks;
pub mod policy;
#[cfg(test)]
mod policy_tests;
pub mod types;
pub mod verify;

pub use diff::unified_diff;
pub use edit_ops::{apply_pending_diff, propose_file_edit};
pub use fs_ops::{list_dir, search_workspace};
pub use hunks::{DiffLine, Hunk, apply_hunk, parse_unified_diff};
pub use policy::{PolicyDecision, validate_verification_command};
pub use types::{
    DEFAULT_VERIFY_TIMEOUT, ExecutorError, ExecutorResult, LIST_DIR_CAP, ListDirArgs, PendingDiff,
    ProposeFileEditArgs, READ_BYTE_BUDGET, ReadFileArgs, RunVerificationArgs, SEARCH_MATCH_CAP,
    SearchWorkspaceArgs, ToolExecutor, ToolName, VerificationOutcome,
};
pub use verify::run_verification;
