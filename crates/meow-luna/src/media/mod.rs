//! Media capture backend for Luna's Visual Workflow Capture tool.
//!
//! Detects native capture tools (`grim`, `wf-recorder`, `ffmpeg`, `scrot`,
//! `screencapture`, …), captures screenshots and short workflow clips, and
//! generates PR-ready Markdown descriptions.
//!
//! Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`. All capture happens via
//! `std::process::Command` so `meow-luna` stays dependency-free and
//! GUI-agnostic.

pub mod base64;
pub mod capture;
pub mod detect;
pub mod pr_markdown;
pub mod recording;

pub use base64::{encode_base64, load_image_part};
pub use capture::{CaptureError, CaptureKind, CapturedAsset, capture_screenshot};
pub use detect::{CaptureCapabilities, detect_capabilities};
pub use pr_markdown::{CaptureRef, ChangedFile, PrMarkdownInput, pr_markdown_block};
pub use recording::{RecordingSession, start_recording};
