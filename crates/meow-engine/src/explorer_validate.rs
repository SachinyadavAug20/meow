//! Pure filename validation for explorer inline inputs (New File / New Folder /
//! Rename). Zero GUI or engine dependencies — pure string logic so it can be
//! unit-tested in isolation.
//!
//! Rejects:
//!   * empty / whitespace-only names
//!   * path separators (`/`, `\`)
//!   * `..` (path traversal) and `.` (current dir)
//!   * NUL bytes
//!   * reserved DOS names (`CON`, `PRN`, `AUX`, `COM1`…`COM9`, `LPT1`…`LPT9`)
//!   * collisions with an existing sibling entry

use std::path::Path;

/// Reserved DOS device names (case-insensitive, with or without extension).
const RESERVED_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Result of validating a proposed filename.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidateNameResult {
    /// The name is acceptable.
    Ok,
    /// The name was empty or whitespace-only.
    Empty,
    /// The name contained a path separator (`/` or `\`).
    Separator,
    /// The name was `.` or `..` (current or parent directory).
    DotDot,
    /// The name contained a NUL byte.
    Nul,
    /// The name is a reserved DOS device name.
    Reserved,
    /// A sibling with this name already exists in `parent`.
    Collision,
}

/// Validate a proposed filename for creation or rename inside `parent`.
///
/// `parent` is the directory the entry will live in (used only for collision
/// detection). Returns [`ValidateNameResult::Ok`] when the name is acceptable,
/// or a specific rejection reason otherwise.
pub fn validate_name(name: &str, parent: &Path) -> ValidateNameResult {
    let trimmed = name.trim();

    // Empty / whitespace-only.
    if trimmed.is_empty() {
        return ValidateNameResult::Empty;
    }

    // NUL bytes are never legal in a filename.
    if name.contains('\0') {
        return ValidateNameResult::Nul;
    }

    // Path separators would escape the intended sibling slot.
    if trimmed.contains('/') || trimmed.contains('\\') {
        return ValidateNameResult::Separator;
    }

    // `.` and `..` refer to the current/parent directory, not a new entry.
    if trimmed == "." || trimmed == ".." {
        return ValidateNameResult::DotDot;
    }

    // Reserved DOS device names (with or without a trailing extension).
    let base = trimmed.split('.').next().unwrap_or(trimmed);
    if RESERVED_NAMES.iter().any(|r| base.eq_ignore_ascii_case(r)) {
        return ValidateNameResult::Reserved;
    }

    // Collision with an existing sibling entry.
    if let Ok(read_dir) = std::fs::read_dir(parent) {
        for entry in read_dir.flatten() {
            if let Ok(n) = entry.file_name().into_string()
                && n == trimmed
            {
                return ValidateNameResult::Collision;
            }
        }
    }

    ValidateNameResult::Ok
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::path::PathBuf;

    fn tmp_dir() -> PathBuf {
        std::env::temp_dir().join("meow-explorer-validate-test")
    }

    #[test]
    fn rejects_empty_and_whitespace() {
        let parent = PathBuf::from("/tmp");
        assert_eq!(validate_name("", &parent), ValidateNameResult::Empty);
        assert_eq!(validate_name("   ", &parent), ValidateNameResult::Empty);
    }

    #[test]
    fn rejects_separators() {
        let parent = PathBuf::from("/tmp");
        assert_eq!(validate_name("a/b", &parent), ValidateNameResult::Separator);
        assert_eq!(
            validate_name("a\\b", &parent),
            ValidateNameResult::Separator
        );
    }

    #[test]
    fn rejects_dot_and_dotdot() {
        let parent = PathBuf::from("/tmp");
        assert_eq!(validate_name(".", &parent), ValidateNameResult::DotDot);
        assert_eq!(validate_name("..", &parent), ValidateNameResult::DotDot);
    }

    #[test]
    fn rejects_nul() {
        let parent = PathBuf::from("/tmp");
        assert_eq!(validate_name("a\0b", &parent), ValidateNameResult::Nul);
    }

    #[test]
    fn rejects_reserved_dos_names() {
        let parent = PathBuf::from("/tmp");
        assert_eq!(validate_name("CON", &parent), ValidateNameResult::Reserved);
        assert_eq!(validate_name("con", &parent), ValidateNameResult::Reserved);
        assert_eq!(validate_name("COM1", &parent), ValidateNameResult::Reserved);
        assert_eq!(
            validate_name("COM1.txt", &parent),
            ValidateNameResult::Reserved
        );
        assert_eq!(validate_name("LPT9", &parent), ValidateNameResult::Reserved);
    }

    #[test]
    fn accepts_valid_names() {
        let parent = PathBuf::from("/tmp");
        assert_eq!(validate_name("file.rs", &parent), ValidateNameResult::Ok);
        assert_eq!(
            validate_name("my-file.txt", &parent),
            ValidateNameResult::Ok
        );
        assert_eq!(validate_name("新建文件夹", &parent), ValidateNameResult::Ok);
        assert_eq!(
            validate_name("file with spaces.rs", &parent),
            ValidateNameResult::Ok
        );
    }

    #[test]
    fn detects_collisions() {
        let dir = tmp_dir();
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::File::create(dir.join("already.rs")).unwrap();

        assert_eq!(
            validate_name("already.rs", &dir),
            ValidateNameResult::Collision
        );
        assert_eq!(validate_name("new_file.rs", &dir), ValidateNameResult::Ok);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
