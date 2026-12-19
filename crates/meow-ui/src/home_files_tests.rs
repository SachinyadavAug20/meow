#[cfg(test)]
mod home_files_tests {
    use crate::home_files::{home_digit_index, home_file_entries};
    use meow_engine::workspace::{FileEntry, Workspace};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    /// Unique temp path per test invocation to avoid collisions when tests
    /// run in parallel (default `cargo test` uses multiple threads).
    fn tmp_path(name: &str, ext: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "meow-test-{}-{}-{}.{}",
            name,
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed),
            ext
        ))
    }

    fn file(path: &str) -> FileEntry {
        FileEntry {
            path: PathBuf::from(path),
            name: path.to_string(),
            is_dir: false,
            open: false,
            children: Vec::new(),
        }
    }

    fn workspace_with(paths: &[&str]) -> Workspace {
        let mut ws = Workspace::new();
        ws.file_tree = paths.iter().map(|p| file(p)).collect();
        ws
    }

    #[test]
    fn digit_keys_map_to_zero_based_row_indices() {
        assert_eq!(home_digit_index('1'), Some(0));
        assert_eq!(home_digit_index('8'), Some(7));
        assert_eq!(home_digit_index('0'), None);
        assert_eq!(home_digit_index('9'), None);
    }

    #[test]
    fn digit_one_resolves_to_first_rendered_entry() {
        let ws = workspace_with(&["/repo/b.rs", "/repo/a.rs"]);
        let recent = vec![PathBuf::from("/repo/z.png")];
        let entries = home_file_entries(&ws, &recent);
        // Image artifacts (`/repo/z.png`) are de-prioritized behind source
        // files. Workspace files are sorted, so `/repo/a.rs` sorts before
        // `/repo/b.rs`; entries[0] is `/repo/a.rs`. Digit '1' must open
        // exactly entries[0].
        let idx = home_digit_index('1').unwrap();
        assert_eq!(entries.get(idx), Some(&PathBuf::from("/repo/a.rs")));
        // Row 8 renders entries[7] — index out of range stays safe.
        let idx8 = home_digit_index('8').unwrap();
        assert!(entries.get(idx8).is_none() || entries.len() == 8);
    }

    #[test]
    fn entries_are_recent_first_then_sorted_workspace_deduped_capped() {
        let ws = workspace_with(&["/repo/c.rs", "/repo/a.rs", "/repo/b.rs"]);
        let old_rs = tmp_path("recent_first", "rs");
        std::fs::write(&old_rs, "fn main() {}").expect("write temp file");
        let recent = vec![
            PathBuf::from("/repo/b.rs"),
            PathBuf::from("/repo/b.rs"),
            old_rs.clone(),
        ];
        let entries = home_file_entries(&ws, &recent);
        assert_eq!(
            entries,
            vec![
                old_rs.clone(),
                PathBuf::from("/repo/a.rs"),
                PathBuf::from("/repo/b.rs"),
                PathBuf::from("/repo/c.rs"),
            ]
        );
        let _ = std::fs::remove_file(&old_rs);
    }

    #[test]
    fn entries_are_capped_at_eight() {
        let paths: Vec<String> = (0..12).map(|i| format!("/repo/f{i:02}.rs")).collect();
        let refs: Vec<&str> = paths.iter().map(String::as_str).collect();
        let ws = workspace_with(&refs);
        assert_eq!(home_file_entries(&ws, &[]).len(), 8);
    }

    /// Image artifacts are de-prioritized behind source files (8-entry cap).
    #[test]
    fn image_artifacts_deprioritized_behind_source_files() {
        let ws = workspace_with(&["/repo/main.rs", "/repo/lib.rs"]);
        let png = tmp_path("image_deprio", "png");
        std::fs::write(&png, b"fake png").expect("write temp png");
        let recent = vec![
            png.clone(),
            PathBuf::from("/repo/docs/screenshots/home.jpg"),
        ];
        let entries = home_file_entries(&ws, &recent);
        let main_path = PathBuf::from("/repo/main.rs");
        let lib_path = PathBuf::from("/repo/lib.rs");
        assert!(entries.iter().any(|e| e == &main_path));
        assert!(entries.iter().any(|e| e == &lib_path));
        // The existing png should not come before source files.
        let main_idx = entries.iter().position(|e| e == &main_path).unwrap();
        let png_idx = entries.iter().position(|e| e == &png);
        match png_idx {
            Some(i) => assert!(i > main_idx, "png should come after main.rs"),
            None => {} // excluded by cap is fine
        }
        let _ = std::fs::remove_file(&png);
    }

    /// Image artifacts alone are still included (nothing else to show).
    #[test]
    fn image_artifacts_included_when_no_source_files() {
        let ws = workspace_with(&[]);
        let png = tmp_path("image_only", "png");
        std::fs::write(&png, b"fake png").expect("write temp png");
        let recent = vec![png.clone()];
        let entries = home_file_entries(&ws, &recent);
        assert_eq!(entries, vec![png.clone()]);
        let _ = std::fs::remove_file(&png);
    }

    /// Non-existent MRU paths are filtered out so deleted/typo files never
    /// appear as phantom entries alongside real files.
    #[test]
    fn nonexistent_recent_entries_are_filtered_out() {
        let ws = workspace_with(&["/repo/main.rs"]);
        // Create a temporary file that exists, and a path that doesn't.
        let existing = tmp_path("nonexistent", "rs");
        std::fs::write(&existing, "fn main() {}").expect("write temp file");
        let nonexistent = PathBuf::from("/repo/nonexistent_file.rs");

        let recent = vec![
            nonexistent.clone(),
            existing.clone(),
            PathBuf::from("/repo/main.rs"),
        ];
        let entries = home_file_entries(&ws, &recent);

        // The nonexistent path must not appear.
        assert!(
            !entries.iter().any(|e| *e == nonexistent),
            "nonexistent path should be filtered out"
        );
        // The existing temp file and main.rs should appear.
        assert!(entries.iter().any(|e| e == &existing));
        assert!(entries.iter().any(|e| *e == PathBuf::from("/repo/main.rs")));

        let _ = std::fs::remove_file(&existing);
    }

    /// Directory entries (which pass `.exists()` but fail `.is_file()`) are
    /// filtered out so they never appear as phantom recent files.
    #[test]
    fn directory_recent_entries_are_filtered_out() {
        let ws = workspace_with(&["/repo/main.rs"]);
        let subdir = tmp_path("directory", "dir");
        std::fs::create_dir_all(&subdir).expect("create temp dir");

        let recent = vec![subdir.clone(), PathBuf::from("/repo/main.rs")];
        let entries = home_file_entries(&ws, &recent);

        // The directory must not appear even though `.exists()` is true.
        assert!(
            !entries.iter().any(|e| *e == subdir),
            "directory should be filtered out by is_file()"
        );
        // main.rs should still appear.
        assert!(entries.iter().any(|e| *e == PathBuf::from("/repo/main.rs")));

        let _ = std::fs::remove_dir(&subdir);
    }

    /// A stale `AGENT.md` MRU entry (missing from disk) is pruned alongside
    /// the real `AGENTS.md`, so no phantom file appears in recent files.
    #[test]
    fn stale_agent_md_pruned_keeping_agents_md() {
        let ws = workspace_with(&["/repo/AGENTS.md", "/repo/src/main.rs"]);
        let recent = vec![
            PathBuf::from("/repo/AGENT.md"),  // stale: does not exist on disk
            PathBuf::from("/repo/AGENTS.md"), // real
        ];
        let entries = home_file_entries(&ws, &recent);

        // AGENT.md must not appear (stale, filtered by is_file()).
        assert!(
            !entries.iter().any(|e| e.file_name().unwrap() == "AGENT.md"),
            "stale AGENT.md must be pruned"
        );
        // AGENTS.md must appear.
        assert!(
            entries
                .iter()
                .any(|e| e.file_name().unwrap() == "AGENTS.md"),
            "real AGENTS.md must appear"
        );
    }

    /// When `workspace.root_dir` is set, recent files outside the workspace
    /// root are excluded so a phantom `AGENT.md` from another project never
    /// appears alongside the real `AGENTS.md`.
    #[test]
    fn outside_workspace_recent_excluded_when_root_dir_set() {
        let mut ws = Workspace::new();
        ws.root_dir = Some(std::path::PathBuf::from("/workspace"));
        ws.file_tree = vec![file("/workspace/src/main.rs")];

        // A recent file outside the workspace root (in /tmp).
        let outside = tmp_path("outside_workspace", "rs");
        std::fs::write(&outside, "fn main() {}").expect("write temp file");

        let recent = vec![outside.clone(), PathBuf::from("/workspace/src/main.rs")];
        let entries = home_file_entries(&ws, &recent);

        // The outside file must not appear.
        assert!(
            !entries.iter().any(|e| *e == outside),
            "outside-workspace file must be excluded when root_dir is set"
        );
        // The workspace file should still appear.
        assert!(
            entries
                .iter()
                .any(|e| *e == PathBuf::from("/workspace/src/main.rs")),
            "workspace file should appear"
        );

        let _ = std::fs::remove_file(&outside);
    }
}
