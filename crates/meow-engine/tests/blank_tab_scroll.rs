//! Regression test for the blank-black-canvas tab-close bug:
//! scrolling a long file past a short file's line count, then closing the long
//! file, must leave the short file active with `scroll_top` clamped to its own
//! bounds — not inheriting the long file's stale global scroll offset.
//!
//! Each tab must remember and restore its own `(top_line, left_col)` via the
//! per-`BufferId` `buffer_scroll` state.

use meow_engine::workspace::Workspace;
use std::path::{Path, PathBuf};

fn write_temp_file(dir: &Path, name: &str, line_count: usize) -> PathBuf {
    let path = dir.join(name);
    let contents: String = (0..line_count).map(|i| format!("line {i}\n")).collect();
    std::fs::write(&path, contents).unwrap();
    path
}

#[test]
fn closing_long_tab_clamps_short_tab_scroll_to_its_bounds() {
    let dir = std::env::temp_dir().join(format!("meow_blank_tab_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    // Short file (10 lines) and a long file (200 lines).
    let short_path = write_temp_file(&dir, "short.c", 10);
    let long_path = write_temp_file(&dir, "long.py", 200);

    let mut ws = Workspace::new();

    // Open the short file first; it starts at scroll_top = 0.
    ws.open_file(&short_path);
    let short_id = ws.active_buffer_id().unwrap();
    assert_eq!(ws.scroll_top, 0);
    assert_eq!(ws.scroll_left, 0);

    // Switch to the long file and scroll it down past the short file's end.
    ws.open_file(&long_path);
    let long_id = ws.active_buffer_id().unwrap();
    assert_ne!(short_id, long_id);
    // Simulate having scrolled the long file to line 150, and remember it.
    ws.save_active_scroll();
    ws.scroll_top = 150;
    ws.scroll_left = 0;
    ws.save_active_scroll();
    // Long tab's scroll_top=150 must be remembered per BufferId.
    assert!(
        ws.buffer_scroll
            .get(&long_id)
            .is_some_and(|s| s.top_line == 150),
        "long tab's scroll_top=150 must be remembered per BufferId"
    );

    // Close the long file: focus returns to short.c. Its scroll must be
    // restored (0) and clamped to its own 10-line bounds — never 150.
    ws.close_active_buffer();

    let active = ws.active_buffer().unwrap();
    let active_line_count = active.line_count();
    assert_eq!(active.title(), "short.c");
    assert_eq!(
        ws.scroll_top, 0,
        "short tab must not inherit long tab's scroll_top=150"
    );
    assert!(
        ws.scroll_top < active_line_count,
        "scroll_top must be within short tab's line count"
    );

    // Direct clamp check: force scroll_top past the short file's end and clamp.
    ws.scroll_top = 999;
    ws.clamp_scroll_for_active_buffer();
    assert_eq!(ws.scroll_top, active_line_count.saturating_sub(1));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn closing_a_tab_clamps_remaining_tab_scroll_to_its_bounds() {
    let dir =
        std::env::temp_dir().join(format!("meow_blank_tab_close_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    let path_a = write_temp_file(&dir, "a.rs", 10);
    let path_b = write_temp_file(&dir, "b.rs", 200);

    let mut ws = Workspace::new();
    ws.open_file(&path_a);
    let id_a = ws.active_buffer_id().unwrap();

    // Open B and scroll it to line 150 (past A's 10-line end).
    ws.open_file(&path_b);
    let id_b = ws.active_buffer_id().unwrap();
    assert_ne!(id_a, id_b);
    ws.scroll_top = 150;
    ws.save_active_scroll();

    // Close B: focus returns to A. A's scroll must be clamped to A's own
    // 10-line bounds — never 150 (B's stale scroll).
    ws.close_active_buffer();

    let active = ws.active_buffer().unwrap();
    let active_line_count = active.line_count();
    assert_eq!(active.title(), "a.rs");
    assert_eq!(id_a, ws.active_buffer_id().unwrap());
    assert!(
        ws.scroll_top < active_line_count,
        "remaining tab must not inherit closed tab's scroll_top=150, got {} for {} lines",
        ws.scroll_top,
        active_line_count
    );

    // Direct clamp check.
    ws.scroll_top = 999;
    ws.clamp_scroll_for_active_buffer();
    assert_eq!(ws.scroll_top, active_line_count.saturating_sub(1));

    let _ = std::fs::remove_dir_all(&dir);
}
