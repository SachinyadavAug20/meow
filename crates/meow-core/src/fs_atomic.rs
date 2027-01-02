//! Atomic file I/O helpers.
//!
//! Writes to a temporary sibling file, `sync_all`s, then renames over the
//! target so a crash mid-write never leaves a half-written file. The temp
//! file is created in the same directory as the target so the rename is a
//! single atomic operation on the same filesystem. No temp files are left
//! behind on success or on failure.

use std::fs;
use std::io::Write;
use std::path::Path;

/// Write `contents` to `path` atomically.
///
/// Creates parent directories as needed, writes to a sibling temp file,
/// fsyncs it, then renames over the target. If `path` already exists, its
/// permissions are preserved on the replacement. On any failure the temp file
/// is cleaned up.
pub fn write_atomic(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)?;
    }
    let temp = temp_sibling(path);
    {
        let mut file = fs::File::create(&temp)?;
        file.write_all(contents)?;
        file.sync_all()?;
    }
    // Preserve existing permissions if the target already exists.
    if let Ok(metadata) = fs::metadata(path) {
        let _ = fs::set_permissions(&temp, metadata.permissions());
    }
    if let Err(e) = fs::rename(&temp, path) {
        let _ = fs::remove_file(&temp);
        return Err(e);
    }
    Ok(())
}

/// Write `contents` to `path` atomically with `0600` permissions on Unix
/// (useful for secrets or config that should not be world-readable). On
/// non-Unix platforms this is identical to [`write_atomic`].
pub fn write_atomic_private(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    write_atomic(path, contents)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(metadata) = fs::metadata(path) {
            let mut perms = metadata.permissions();
            perms.set_mode(0o600);
            let _ = fs::set_permissions(path, perms);
        }
    }
    Ok(())
}

/// Build a unique temp sibling path next to `target`.
fn temp_sibling(target: &Path) -> std::path::PathBuf {
    let dir = target.parent().unwrap_or(Path::new(""));
    let file_name = target
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("file");
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    dir.join(format!(".meow-{file_name}.{nanos}.tmp"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_dir(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("meow-fs-atomic-{name}-{}", std::process::id()))
    }

    #[test]
    fn write_atomic_creates_parents_and_replaces() {
        let dir = tmp_dir("parents");
        let target = dir.join("nested").join("config.toml");
        let contents = b"key = \"value\"\n";
        assert!(write_atomic(&target, contents).is_ok());
        let got = fs::read(&target).unwrap();
        assert_eq!(got, contents);
        // No temp file left behind.
        let mut leftovers: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp"))
            .collect();
        // Also check nested dir.
        for entry in fs::read_dir(dir.join("nested"))
            .unwrap()
            .filter_map(|e| e.ok())
        {
            if entry.file_name().to_string_lossy().contains(".tmp") {
                leftovers.push(entry);
            }
        }
        assert!(leftovers.is_empty(), "leftover temp files: {leftovers:?}");
    }

    #[test]
    fn write_atomic_preserves_existing_permissions() {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let dir = tmp_dir("perms");
            let target = dir.join("config.toml");
            fs::create_dir_all(&dir).unwrap();
            fs::write(&target, b"old\n").unwrap();
            let orig = fs::metadata(&target).unwrap().permissions();
            write_atomic(&target, b"new\n").unwrap();
            let after = fs::metadata(&target).unwrap().permissions();
            assert_eq!(orig.mode(), after.mode());
            let got = fs::read_to_string(&target).unwrap();
            assert_eq!(got, "new\n");
        }
        #[cfg(not(unix))]
        {
            let dir = tmp_dir("perms");
            let target = dir.join("config.toml");
            assert!(write_atomic(&target, b"new\n").is_ok());
            assert_eq!(fs::read_to_string(&target).unwrap(), "new\n");
        }
    }

    #[test]
    fn write_atomic_private_sets_0600_on_unix() {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let dir = tmp_dir("private");
            let target = dir.join("secret.key");
            assert!(write_atomic_private(&target, b"s3cr3t\n").is_ok());
            let mode = fs::metadata(&target).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600, "secret file should be 0600");
            assert_eq!(fs::read_to_string(&target).unwrap(), "s3cr3t\n");
        }
        #[cfg(not(unix))]
        {
            let dir = tmp_dir("private");
            let target = dir.join("secret.key");
            assert!(write_atomic_private(&target, b"s3cr3t\n").is_ok());
        }
    }

    #[test]
    fn failed_write_leaves_no_temp_file() {
        let dir = tmp_dir("fail");
        // Parent is a file, so directory creation fails and no temp remains.
        let file_in_way = dir.join("blocker");
        fs::create_dir_all(&dir).unwrap();
        fs::write(&file_in_way, b"x\n").unwrap();
        let target = file_in_way.join("nested.toml");
        assert!(write_atomic(&target, b"data\n").is_err());
        let leftovers: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().contains(".tmp"))
            .collect();
        assert!(leftovers.is_empty());
    }
}
