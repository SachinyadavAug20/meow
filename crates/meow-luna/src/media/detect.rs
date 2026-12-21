//! Capture tool detection.
//!
//! Auto-detects which native capture tools are available in `PATH` without
//! failing when optional tools are absent. Returns a `CaptureCapabilities`
//! that the UI can render as exact install hints (e.g.
//! `pacman -S grim wf-recorder ffmpeg`).

use std::fmt;

/// Which platform the detector is running on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CapturePlatform {
    #[default]
    Unknown,
    LinuxWayland,
    LinuxX11,
    MacOs,
    Windows,
}

impl fmt::Display for CapturePlatform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CapturePlatform::LinuxWayland => write!(f, "Linux (Wayland/Hyprland)"),
            CapturePlatform::LinuxX11 => write!(f, "Linux (X11)"),
            CapturePlatform::MacOs => write!(f, "macOS"),
            CapturePlatform::Windows => write!(f, "Windows"),
            CapturePlatform::Unknown => write!(f, "unknown platform"),
        }
    }
}

/// A single detected capture tool and whether it's present.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaptureTool {
    pub name: &'static str,
    /// Human-readable purpose of the tool.
    pub purpose: &'static str,
    /// `true` when the binary was found in `PATH`.
    pub present: bool,
}

/// Capabilities of the current host: which capture tools are available, the
/// detected platform, and exact install hints for anything missing.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CaptureCapabilities {
    pub platform: CapturePlatform,
    pub tools: Vec<CaptureTool>,
    /// Screenshot capability (PNG) is available.
    pub can_screenshot: bool,
    /// Video/GIF recording capability (MP4/GIF) is available.
    pub can_record: bool,
}

impl CaptureCapabilities {
    /// A short, copy-pasteable install hint for the missing tools on this
    /// platform (empty when everything needed is present).
    pub fn install_hint(&self) -> String {
        let missing: Vec<&CaptureTool> = self.tools.iter().filter(|t| !t.present).collect();
        if missing.is_empty() {
            return String::new();
        }
        let names: Vec<&str> = missing.iter().map(|t| t.name).collect();
        let pkg = match self.platform {
            CapturePlatform::LinuxWayland => match names.as_slice() {
                _ if names.contains(&"grim") && names.contains(&"hyprctl") => {
                    "pacman -S grim hyprctl wf-recorder ffmpeg"
                }
                _ if names.contains(&"grim") => "pacman -S grim",
                _ if names.contains(&"wf-recorder") => "pacman -S wf-recorder ffmpeg",
                _ => "pacman -S grim wf-recorder ffmpeg",
            },
            CapturePlatform::LinuxX11 => "pacman -S scrot imagemagick ffmpeg",
            CapturePlatform::MacOs => "brew install ffmpeg  # screencapture ships with macOS",
            _ => &format!("install: {}", names.join(" ")),
        };
        format!("missing capture tools: {}  →  {}", names.join(", "), pkg)
    }
}

/// Detect the platform from `target_os` plus `uname`-style signals where
/// available, then probe each capture tool in `PATH`.
pub fn detect_capabilities() -> CaptureCapabilities {
    let platform = detect_platform();
    let mut tools: Vec<CaptureTool> = match platform {
        CapturePlatform::LinuxWayland => vec![
            CaptureTool {
                name: "grim",
                purpose: "PNG screenshot",
                present: which("grim"),
            },
            CaptureTool {
                name: "hyprctl",
                purpose: "active window geometry",
                present: which("hyprctl"),
            },
            CaptureTool {
                name: "wf-recorder",
                purpose: "MP4/GIF workflow clip",
                present: which("wf-recorder"),
            },
            CaptureTool {
                name: "ffmpeg",
                purpose: "transcode to PR-ready MP4/GIF",
                present: which("ffmpeg"),
            },
        ],
        CapturePlatform::LinuxX11 => vec![
            CaptureTool {
                name: "scrot",
                purpose: "PNG screenshot",
                present: which("scrot"),
            },
            CaptureTool {
                name: "import",
                purpose: "PNG screenshot (ImageMagick)",
                present: which("import"),
            },
            CaptureTool {
                name: "ffmpeg",
                purpose: "MP4/GIF workflow clip + transcode",
                present: which("ffmpeg"),
            },
        ],
        CapturePlatform::MacOs => vec![
            CaptureTool {
                name: "screencapture",
                purpose: "PNG screenshot",
                present: which("screencapture"),
            },
            CaptureTool {
                name: "ffmpeg",
                purpose: "MP4/GIF workflow clip + transcode",
                present: which("ffmpeg"),
            },
        ],
        _ => vec![CaptureTool {
            name: "ffmpeg",
            purpose: "MP4/GIF workflow clip + transcode",
            present: which("ffmpeg"),
        }],
    };

    let can_screenshot = tools
        .iter()
        .any(|t| t.present && matches!(t.name, "grim" | "scrot" | "import" | "screencapture"));
    let can_record = tools.iter().any(|t| t.present && t.name == "wf-recorder")
        || (platform == CapturePlatform::MacOs
            && tools.iter().any(|t| t.present && t.name == "ffmpeg"))
        || tools.iter().any(|t| t.present && t.name == "ffmpeg");

    tools.sort_by(|a, b| a.name.cmp(b.name));

    CaptureCapabilities {
        platform,
        tools,
        can_screenshot,
        can_record,
    }
}

/// Probe a single binary name in `PATH`.
fn which(name: &str) -> bool {
    std::env::var_os("PATH")
        .map(|paths| {
            std::env::split_paths(&paths).any(|dir| {
                let mut p = dir;
                p.push(name);
                if cfg!(target_os = "windows") {
                    p.set_extension("exe");
                }
                p.is_file()
            })
        })
        .unwrap_or(false)
}

/// Best-effort platform detection at compile/runtime.
fn detect_platform() -> CapturePlatform {
    match std::env::consts::OS {
        "linux" => {
            // Prefer Wayland when a Wayland compositor env var is set.
            if std::env::var_os("WAYLAND_DISPLAY").is_some()
                || std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some()
            {
                CapturePlatform::LinuxWayland
            } else {
                CapturePlatform::LinuxX11
            }
        }
        "macos" => CapturePlatform::MacOs,
        "windows" => CapturePlatform::Windows,
        _ => CapturePlatform::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detect_returns_capabilities() {
        let caps = detect_capabilities();
        // At minimum we should always produce a platform + tool list.
        assert!(!caps.tools.is_empty() || matches!(caps.platform, CapturePlatform::Unknown));
        assert_eq!(
            caps.can_screenshot,
            caps.tools.iter().any(|t| t.present && t.name == "grim")
        );
    }

    #[test]
    fn install_hint_empty_when_all_present() {
        let caps = CaptureCapabilities {
            platform: CapturePlatform::LinuxWayland,
            ..Default::default()
        };
        // Nothing missing when no tools are listed.
        assert_eq!(caps.install_hint(), "");
    }

    #[test]
    fn install_hint_lists_missing() {
        let caps = CaptureCapabilities {
            platform: CapturePlatform::LinuxWayland,
            tools: vec![
                CaptureTool {
                    name: "grim",
                    purpose: "screenshot",
                    present: false,
                },
                CaptureTool {
                    name: "ffmpeg",
                    purpose: "transcode",
                    present: true,
                },
            ],
            can_screenshot: false,
            can_record: true,
        };
        let hint = caps.install_hint();
        assert!(hint.contains("grim"));
        assert!(!hint.contains("ffmpeg"));
    }
}
