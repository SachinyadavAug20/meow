//! Human voice engine: learns personal writing style from notes/PRs and
//! drafts replies in the user's authentic voice.
//!
//! Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`. Draft-only output;
//! never auto-posts to any external service.

pub mod corpus;
pub mod reply_drafter;
pub mod voice_profiler;

pub use corpus::{CorpusEntry, CorpusKind, ingest_folder, redact_secrets};
pub use reply_drafter::{DraftInput, DraftReply, draft_reply};
pub use voice_profiler::{Stylometrics, compute_stylometrics, generate_voice_skill};
