//! Screenshot capture.
//!
//! `capture_screenshot` saves a timestamped PNG under
//! `<output_dir>/.meow/captures/` and returns a `CapturedAsset`.
//!
//! Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

/// Error from a capture operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CaptureError {
    /// No usable screenshot/recorder tool found in `PATH`.
    NoToolAvailable(String),
    /// The `std::process::Command` failed to spawn.
    Io(String),
    /// The child process exited with a non-zero status.
    CommandFailed { tool: String, code: Option<i32> },
    /// ffmpeg transcode failed.
    TranscodeFailed(String),
    /// The resulting asset exceeds the PR size budget.
    OverSizeBudget { bytes: u64, budget: u64 },
}

impl std::fmt::Display for CaptureError {
    fn fmt(self: &CaptureError, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CaptureError::NoToolAvailable(t) => write!(f, "no capture tool available: {t}"),
            CaptureError::Io(e) => write!(f, "io error: {e}"),
            CaptureError::CommandFailed { tool, code } => {
                write!(f, "command `{tool}` failed (exit code: {code:?})")
            }
            CaptureError::TranscodeFailed(e) => write!(f, "ffmpeg transcode failed: {e}"),
            CaptureError::OverSizeBudget { bytes, budget } => {
                write!(f, "asset {bytes} bytes exceeds PR budget of {budget} bytes")
            }
        }
    }
}

impl std::error::Error for CaptureError {}

impl From<std::io::Error> for CaptureError {
    fn from(e: std::io::Error) -> Self {
        CaptureError::Io(e.to_string())
    }
}

/// A captured screenshot or clip artifact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapturedAsset {
    /// Absolute path to the captured file.
    pub path: PathBuf,
    /// `screenshot` or `recording`.
    pub kind: CaptureKind,
    /// Image width in pixels (screenshots only).
    pub width: Option<u32>,
    /// Image height in pixels (screenshots only).
    pub height: Option<u32>,
    /// File size in bytes.
    pub size_bytes: u64,
}

/// Kind of captured asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CaptureKind {
    #[default]
    Screenshot,
    Recording,
}

/// PR size budget for a captured clip: <= 10 MB is GitHub-PR friendly.
pub const PR_SIZE_BUDGET: u64 = 10 * 1024 * 1024;

/// Build a timestamped capture path under `<output_dir>/.meow/captures/`.
pub fn final_capture_path(output_dir: &Path, label: &str, ext: &str) -> PathBuf {
    let ts = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let safe: String = label
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    output_dir.join(format!(".meow/captures/{ts}-{safe}.{ext}"))
}

/// Capture a screenshot (PNG) using the best available tool for the platform.
pub fn capture_screenshot(output_dir: &Path, label: &str) -> Result<CapturedAsset, CaptureError> {
    let caps = super::detect::detect_capabilities();
    if !caps.can_screenshot {
        return Err(CaptureError::NoToolAvailable(
            "no screenshot tool (grim/scrot/import/screencapture) found in PATH".into(),
        ));
    }

    let final_path = final_capture_path(output_dir, label, "png");
    fs::create_dir_all(final_path.parent().unwrap_or(output_dir))?;

    let (tool, args) = match caps.platform {
        super::detect::CapturePlatform::LinuxWayland => {
            if caps.tools.iter().any(|t| t.name == "grim" && t.present) {
                ("grim".to_string(), vec![])
            } else {
                return Err(CaptureError::NoToolAvailable("grim not found".into()));
            }
        }
        super::detect::CapturePlatform::LinuxX11 => {
            if caps.tools.iter().any(|t| t.name == "scrot" && t.present) {
                ("scrot".to_string(), vec![])
            } else if caps.tools.iter().any(|t| t.name == "import" && t.present) {
                ("import".to_string(), vec![])
            } else {
                return Err(CaptureError::NoToolAvailable(
                    "scrot/import not found".into(),
                ));
            }
        }
        super::detect::CapturePlatform::MacOs => {
            ("screencapture".to_string(), vec!["-x".to_string()])
        }
        _ => {
            return Err(CaptureError::NoToolAvailable(
                "no screenshot tool for this platform".into(),
            ));
        }
    };

    let status = Command::new(&tool)
        .args(&args)
        .arg(&final_path)
        .status()
        .map_err(|e| CaptureError::Io(format!("spawn {tool}: {e}")))?;

    if !status.success() {
        return Err(CaptureError::CommandFailed {
            tool,
            code: status.code(),
        });
    }

    let size = fs::metadata(&final_path)?.len();
    Ok(CapturedAsset {
        path: final_path,
        kind: CaptureKind::Screenshot,
        width: None,
        height: None,
        size_bytes: size,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_error_display() {
        let e = CaptureError::NoToolAvailable("grim".into());
        assert!(e.to_string().contains("grim"));
        let e = CaptureError::OverSizeBudget {
            bytes: 20_000_000,
            budget: 10_000_000,
        };
        assert!(e.to_string().contains("10000000"));
    }

    #[test]
    fn final_capture_path_is_timestamped() {
        let p = final_capture_path(Path::new("/tmp/out"), "my label", "png");
        assert!(p.to_string_lossy().contains(".meow/captures/"));
        assert!(p.extension().and_then(|e| e.to_str()) == Some("png"));
    }
}
