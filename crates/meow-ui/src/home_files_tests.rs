#[cfg(test)]
mod home_files_tests {
    use crate::home_files::{home_digit_index, home_file_entries};
    use meow_engine::workspace::{FileEntry, Workspace};
    use std::path::PathBuf;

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
        let recent = vec![
            PathBuf::from("/repo/b.rs"),
            PathBuf::from("/repo/b.rs"),
            PathBuf::from("/old.rs"),
        ];
        let entries = home_file_entries(&ws, &recent);
        assert_eq!(
            entries,
            vec![
                PathBuf::from("/repo/b.rs"),
                PathBuf::from("/old.rs"),
                PathBuf::from("/repo/a.rs"),
                PathBuf::from("/repo/c.rs"),
            ]
        );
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
        let recent = vec![
            PathBuf::from("/repo/docs/screenshots/editor.png"),
            PathBuf::from("/repo/docs/screenshots/home.jpg"),
        ];
        let entries = home_file_entries(&ws, &recent);
        let main_path = PathBuf::from("/repo/main.rs");
        let lib_path = PathBuf::from("/repo/lib.rs");
        assert!(entries.iter().any(|e| e == &main_path));
        assert!(entries.iter().any(|e| e == &lib_path));
        let main_idx = entries.iter().position(|e| e == &main_path).unwrap();
        let png_path = PathBuf::from("/repo/docs/screenshots/editor.png");
        let png_idx = entries.iter().position(|e| e == &png_path);
        match png_idx {
            Some(i) => assert!(i > main_idx, "png should come after main.rs"),
            None => {} // excluded by cap is fine
        }
    }

    /// Image artifacts alone are still included (nothing else to show).
    #[test]
    fn image_artifacts_included_when_no_source_files() {
        let ws = workspace_with(&[]);
        let recent = vec![PathBuf::from("/repo/docs/screenshots/editor.png")];
        let entries = home_file_entries(&ws, &recent);
        let png_path = PathBuf::from("/repo/docs/screenshots/editor.png");
        assert_eq!(entries, vec![png_path]);
    }
}
