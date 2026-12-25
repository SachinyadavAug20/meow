//! Atomic workspace replace application.
//!
//! Writes replaced content atomically (temp file + rename in the same
//! directory). Pure `std`.

use regex::RegexBuilder;
use std::path::{Path, PathBuf};

/// Apply the workspace replace: for every file containing `needle`, write the
/// replaced content atomically (temp file + rename in the same directory).
///
/// Returns `(total_replacements, modified_paths)`. Rejects empty `needle`.
pub fn apply_workspace_replace(
    root: &Path,
    needle: &str,
    replacement: &str,
    case_sensitive: bool,
) -> Result<(usize, Vec<PathBuf>), String> {
    if needle.is_empty() {
        return Err("replace needle must not be empty".to_string());
    }
    let preview = crate::workspace_replace::preview_workspace_replace(root, needle, case_sensitive);
    if preview.per_file.is_empty() {
        return Ok((0, Vec::new()));
    }

    let _needle_lc = if case_sensitive {
        None
    } else {
        Some(needle.to_lowercase())
    };
    let mut total_replacements = 0usize;
    let mut modified_paths: Vec<PathBuf> = Vec::new();

    for (path, _) in preview.per_file {
        let Ok(metadata) = std::fs::metadata(&path) else {
            continue;
        };
        if metadata.len() > crate::workspace_replace::MAX_FILE_BYTES {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        if text.contains('\0') {
            continue;
        }

        let replaced = if case_sensitive {
            text.replace(needle, replacement)
        } else {
            replace_case_insensitive(&text, needle, needle, replacement)
        };
        if replaced == text {
            continue; // no actual change
        }

        let count = count_occurrences(&text, needle, None, case_sensitive);
        let dir = path.parent().unwrap_or(std::path::Path::new(""));
        let temp_name = format!(
            ".meow-replace-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        );
        let temp_path = dir.join(temp_name);

        // Write temp file in the same directory, then rename over target.
        {
            let mut file = match std::fs::File::create(&temp_path) {
                Ok(f) => f,
                Err(e) => {
                    let _ = std::fs::remove_file(&temp_path);
                    return Err(format!("temp file create failed: {e}"));
                }
            };
            use std::io::Write;
            if file.write_all(replaced.as_bytes()).is_err() || file.sync_all().is_err() {
                let _ = std::fs::remove_file(&temp_path);
                return Err("temp file write failed".to_string());
            }
        }
        // Preserve permissions if target exists.
        if let Ok(meta) = std::fs::metadata(&path) {
            let _ = std::fs::set_permissions(&temp_path, meta.permissions());
        }
        if std::fs::rename(&temp_path, &path).is_err() {
            let _ = std::fs::remove_file(&temp_path);
            return Err(format!("atomic rename failed for {}", path.display()));
        }

        total_replacements += count;
        modified_paths.push(path);
    }

    modified_paths.sort();
    Ok((total_replacements, modified_paths))
}

/// Case-insensitive literal replace: find `needle` using case-insensitive
/// regex (escaped) so Unicode characters like İ/ß/Σ never cause byte-offset
/// panics from `to_lowercase()` byte-length changes.
fn replace_case_insensitive(
    text: &str,
    needle: &str,
    _needle_lc: &str,
    replacement: &str,
) -> String {
    let pattern = regex::escape(needle);
    match RegexBuilder::new(&pattern).case_insensitive(true).build() {
        Ok(re) => re.replace_all(text, replacement).to_string(),
        Err(_) => text.to_string(),
    }
}

/// Case-insensitive occurrence count using regex (no `to_lowercase()` panics).
fn count_occurrences_ci(text: &str, needle: &str) -> usize {
    let pattern = regex::escape(needle);
    match RegexBuilder::new(&pattern).case_insensitive(true).build() {
        Ok(re) => re.find_iter(text).count(),
        Err(_) => 0,
    }
}

fn count_occurrences(
    text: &str,
    needle: &str,
    _needle_lc: Option<&str>,
    case_sensitive: bool,
) -> usize {
    if case_sensitive {
        text.match_indices(needle).count()
    } else {
        count_occurrences_ci(text, needle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_atomic_replace_and_count() {
        let dir = std::env::temp_dir().join(format!("meow_replace_apply_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.txt"), "foo bar foo").unwrap();

        let (count, paths) = apply_workspace_replace(&dir, "foo", "baz", false).unwrap();
        assert_eq!(count, 2);
        assert_eq!(paths.len(), 1);
        let content = std::fs::read_to_string(dir.join("a.txt")).unwrap();
        assert_eq!(content, "baz bar baz");

        // No stray temp files.
        let temps: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.file_name()
                    .to_str()
                    .map(|s| s.starts_with(".meow-replace-"))
                    .unwrap_or(false)
            })
            .collect();
        assert!(temps.is_empty(), "stray temp files: {temps:?}");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn apply_rejects_empty_needle() {
        let err = apply_workspace_replace(std::path::Path::new(""), "", "x", false);
        assert!(err.is_err());
    }
}
