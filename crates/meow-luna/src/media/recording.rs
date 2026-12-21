//! Workflow-clip recording.
//!
//! `start_recording` spawns a `wf-recorder` (or platform equivalent) child
//! process writing to a temp file. `RecordingSession::stop_recording` stops
//! it and optionally transcodes via `ffmpeg` to a PR-friendly asset
//! (<= 10 MB). `RecordingSession` implements `Drop` so recorders can never
//! leak into zombies.
//!
//! Pure `std`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

use super::capture::{
    CaptureError, CaptureKind, CapturedAsset, PR_SIZE_BUDGET, final_capture_path,
};

/// A managed recording session. Dropping it stops (kills) the recorder child
/// process if it is still running — no zombie recorders.
pub struct RecordingSession {
    /// The spawned recorder child (None once stopped).
    child: Option<Child>,
    /// The raw output file the recorder is writing to.
    raw_output: PathBuf,
    /// Directory the final asset will live in.
    output_dir: PathBuf,
    /// Label used for the timestamped filename.
    label: String,
    /// Whether `stop_recording` has already been called.
    stopped: bool,
}

impl RecordingSession {
    /// Stop the recorder and transcode (if ffmpeg is available) to a
    /// PR-ready asset, otherwise keep the raw recording.
    pub fn stop_recording(mut self) -> Result<CapturedAsset, CaptureError> {
        if self.stopped {
            return Err(CaptureError::Io("recorder already stopped".into()));
        }
        self.stopped = true;

        // Terminate the recorder gracefully, then fall back to kill.
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }

        let raw_exists = self.raw_output.exists();
        let raw_size = if raw_exists {
            fs::metadata(&self.raw_output).map(|m| m.len()).unwrap_or(0)
        } else {
            0
        };

        // Attempt an ffmpeg transcode to a lightweight PR-ready asset.
        if let Ok(asset) = try_transcode(&self, raw_size) {
            return Ok(asset);
        }

        // No ffmpeg / transcode failed: keep the raw recording if present.
        if raw_exists && raw_size > 0 {
            let final_path = final_capture_path(&self.output_dir, &self.label, "mp4");
            fs::rename(&self.raw_output, &final_path)
                .or_else(|_| fs::copy(&self.raw_output, &final_path).map(|_| ()))?;
            let size = fs::metadata(&final_path)?.len();
            if size > PR_SIZE_BUDGET {
                return Err(CaptureError::OverSizeBudget {
                    bytes: size,
                    budget: PR_SIZE_BUDGET,
                });
            }
            return Ok(CapturedAsset {
                path: final_path,
                kind: CaptureKind::Recording,
                width: None,
                height: None,
                size_bytes: size,
            });
        }

        Err(CaptureError::NoToolAvailable(
            "no recording output produced".into(),
        ))
    }
}

impl Drop for RecordingSession {
    fn drop(&mut self) {
        if !self.stopped {
            if let Some(mut child) = self.child.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
            // Best-effort: remove any orphaned raw recording file.
            let _ = fs::remove_file(&self.raw_output);
        }
    }
}

/// Start recording a workflow clip.
///
/// Spawns `wf-recorder` (Wayland) or `ffmpeg` (macOS) writing to a temp file
/// in `output_dir`. Returns a `RecordingSession` whose `Drop` guarantees the
/// recorder is killed on scope exit.
pub fn start_recording(output_dir: &Path, label: &str) -> Result<RecordingSession, CaptureError> {
    fs::create_dir_all(output_dir)?;
    let caps = super::detect::detect_capabilities();

    let raw_output = final_capture_path(output_dir, &format!("{label}-recording"), "tmp");
    let (cmd, args) = match caps.platform {
        super::detect::CapturePlatform::LinuxWayland => {
            if caps
                .tools
                .iter()
                .any(|t| t.name == "wf-recorder" && t.present)
            {
                (
                    "wf-recorder".to_string(),
                    vec!["-o".to_string(), raw_output.to_string_lossy().to_string()],
                )
            } else {
                return Err(CaptureError::NoToolAvailable(
                    "wf-recorder not found in PATH".into(),
                ));
            }
        }
        super::detect::CapturePlatform::MacOs => {
            if caps.tools.iter().any(|t| t.name == "ffmpeg" && t.present) {
                (
                    "ffmpeg".to_string(),
                    vec![
                        "-f".into(),
                        "avfoundation".into(),
                        "-i".into(),
                        "1".into(),
                        "-r".into(),
                        "24".into(),
                        raw_output.to_string_lossy().to_string(),
                    ],
                )
            } else {
                return Err(CaptureError::NoToolAvailable(
                    "ffmpeg not found in PATH".into(),
                ));
            }
        }
        _ => {
            return Err(CaptureError::NoToolAvailable(
                "no recording tool for this platform".into(),
            ));
        }
    };

    let child = Command::new(&cmd)
        .args(&args)
        .spawn()
        .map_err(|e| CaptureError::Io(format!("spawn {cmd}: {e}")))?;

    Ok(RecordingSession {
        child: Some(child),
        raw_output,
        output_dir: output_dir.to_path_buf(),
        label: label.to_string(),
        stopped: false,
    })
}

/// Try to transcode the raw recording via ffmpeg into a PR-ready asset
/// (<= `PR_SIZE_BUDGET`). Returns `Err` when ffmpeg is absent or the
/// transcode fails, so the caller can fall back to the raw file.
fn try_transcode(
    session: &RecordingSession,
    _raw_size: u64,
) -> Result<CapturedAsset, CaptureError> {
    if !std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).any(|d| d.join("ffmpeg").is_file()))
        .unwrap_or(false)
    {
        return Err(CaptureError::NoToolAvailable("ffmpeg not found".into()));
    }

    let final_path = final_capture_path(&session.output_dir, &session.label, "mp4");
    // Two-pass friendly single-shot: scale to 720p cap + modest bitrate.
    let status = Command::new("ffmpeg")
        .args([
            "-y",
            "-i",
            &session.raw_output.to_string_lossy(),
            "-vf",
            "scale=-2:min(720,ih)",
            "-b:v",
            "1M",
            "-maxrate",
            "1M",
            "-bufsize",
            "2M",
            "-an",
            &final_path.to_string_lossy(),
        ])
        .status()
        .map_err(|e| CaptureError::Io(format!("spawn ffmpeg: {e}")))?;

    if !status.success() {
        return Err(CaptureError::TranscodeFailed(
            "ffmpeg exited non-zero".into(),
        ));
    }

    let size = fs::metadata(&final_path)?.len();
    if size > PR_SIZE_BUDGET {
        return Err(CaptureError::OverSizeBudget {
            bytes: size,
            budget: PR_SIZE_BUDGET,
        });
    }

    Ok(CapturedAsset {
        path: final_path,
        kind: CaptureKind::Recording,
        width: None,
        height: None,
        size_bytes: size,
    })
}
