//! Deterministic Prompt Proxy: write a rough prompt -> explicit, anti-slop
//! execution prompt for user review.
//!
//! Pipeline: `collector` gathers a `ProxyBundle`; `compiler` runs a dedicated
//! Proxy Pass to compile it; the UI shows the result for review before sending
//! to the main agent.
//!
//! Pure `std` + `ureq`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

pub mod collector;
pub mod compiler;

pub use collector::ProxyBundle;
pub use compiler::{CompiledPrompt, ProxyError, compile};
