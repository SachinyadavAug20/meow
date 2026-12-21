//! Binary discovery for language servers.
//!
//! Finds server executables on `$PATH` with fallback to `~/.cargo/bin` and
//! `~/.local/bin`, which are commonly omitted from `$PATH` in Wayland/desktop
//! launches.

use std::path::{Path, PathBuf};

/// Find the full path of an executable `binary` on `$PATH`, checking the
/// executable bit on Unix. Never shells out to `which`.
///
/// Falls back to `~/.cargo/bin` and `~/.local/bin` when `$PATH` (e.g. in a
/// Wayland/desktop launch) omits them, so servers installed via rustup or
/// pipx are still discoverable.
///
/// For tests, `MEOW_LSP_TEST_BINARY` overrides the binary path entirely.
pub fn find_binary_in_path(binary: &str) -> Option<String> {
    // Test override: MEOW_LSP_TEST_BINARY points to a mock server executable.
    if let Ok(test_bin) = std::env::var("MEOW_LSP_TEST_BINARY") {
        let path = PathBuf::from(&test_bin);
        if is_executable(&path) {
            return Some(test_bin);
        }
    }
    // 1. Check $PATH first.
    if let Some(path) = std::env::var_os("PATH")
        && let Some(found) = find_in_entries(binary, std::env::split_paths(&path))
    {
        return Some(found);
    }
    // 2. Fallback: ~/.cargo/bin.
    if let Some(home) = std::env::var_os("HOME") {
        let mut cargo_bin = home.clone();
        cargo_bin.push(".cargo/bin");
        if let Some(found) = find_in_entries(binary, std::iter::once(PathBuf::from(cargo_bin))) {
            return Some(found);
        }
        // 3. Fallback: ~/.local/bin.
        let mut local_bin = home;
        local_bin.push(".local/bin");
        if let Some(found) = find_in_entries(binary, std::iter::once(PathBuf::from(local_bin))) {
            return Some(found);
        }
    }
    None
}

/// Search `binary` across a set of `PATH`-style entries.
fn find_in_entries(binary: &str, entries: impl Iterator<Item = PathBuf>) -> Option<String> {
    for entry in entries {
        let candidate = entry.join(binary);
        if is_executable(&candidate) {
            return candidate.to_str().map(|s| s.to_string());
        }
    }
    None
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .map(|m| m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

#[cfg(not(unix))]
fn is_executable(path: &Path) -> bool {
    path.is_file()
}
