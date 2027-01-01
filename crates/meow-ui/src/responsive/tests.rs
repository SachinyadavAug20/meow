use super::*;

#[test]
fn layout_invariant_never_overflows_width() {
    let prefs = LayoutPrefs::new();
    for (w, h) in [
        (640.0, 480.0),
        (800.0, 600.0),
        (960.0, 540.0),
        (960.0, 1080.0),
        (1280.0, 720.0),
        (1920.0, 1080.0),
        (2560.0, 1440.0),
        (3840.0, 2160.0),
    ] {
        let lay = solve_workbench_layout(w, h, prefs, true, true, true, true);
        let used = lay.rail_w + lay.sidebar_w + lay.editor_w + lay.luna_w;
        assert!(
            used <= w + 1.0, // 1px float tolerance
            "width overflow at {}x{}: used={} > {}",
            w,
            h,
            used,
            w
        );
        let chrome = TAB_BAR_H + STATUS_BAR_H;
        let vert = chrome + lay.editor_h + lay.drawer_h;
        assert!(
            vert <= h + 1.0,
            "height overflow at {}x{}: vert={} > {}",
            w,
            h,
            vert,
            h
        );
        assert!(lay.editor_w >= 0.0);
        assert!(lay.editor_h >= 0.0);
    }
}

#[test]
fn editor_canvas_floor_preserved_at_large_sizes() {
    let prefs = LayoutPrefs::new();
    let lay = solve_workbench_layout(1920.0, 1080.0, prefs, true, true, true, true);
    assert!(lay.editor_w >= 260.0);
    assert!(lay.editor_h >= 140.0);
}

#[test]
fn compact_collapses_non_focused_panel() {
    let prefs = LayoutPrefs::new();
    // Wide enough that both fit -> neither collapsed.
    let wide = solve_workbench_layout(1920.0, 1080.0, prefs, true, true, false, true);
    assert!(wide.sidebar_w > 0.0);
    assert!(wide.luna_w > 0.0);
    // Compact with both open -> non-focused (right) collapsed when focused=left.
    let compact = solve_workbench_layout(800.0, 600.0, prefs, true, true, false, true);
    assert_eq!(
        compact.luna_w, 0.0,
        "right dock should collapse on compact when left focused"
    );
    assert!(compact.sidebar_w > 0.0);
    assert!(compact.hide_minimap);
    // Compact with right focused -> left collapsed.
    let compact_r = solve_workbench_layout(800.0, 600.0, prefs, true, true, false, false);
    assert_eq!(
        compact_r.sidebar_w, 0.0,
        "left sidebar should collapse on compact when right focused"
    );
    assert!(compact_r.luna_w > 0.0);
}

#[test]
fn short_height_caps_sticky_scroll_to_one() {
    let prefs = LayoutPrefs::new();
    let norm = solve_workbench_layout(1920.0, 1080.0, prefs, false, false, false, true);
    assert_eq!(norm.sticky_scroll_max_rows, 3);
    let short = solve_workbench_layout(1920.0, 500.0, prefs, false, false, false, true);
    assert_eq!(short.sticky_scroll_max_rows, 1);
    assert!(short.short_height);
}

#[test]
fn short_height_tightens_drawer() {
    let prefs = LayoutPrefs::new();
    let norm = solve_workbench_layout(1920.0, 1080.0, prefs, false, false, true, true);
    let short = solve_workbench_layout(1920.0, 500.0, prefs, false, false, true, true);
    assert!(short.drawer_h <= norm.drawer_h);
}

#[test]
fn clamp_modal_never_exceeds_viewport() {
    let (w, h) = clamp_modal_size(640.0, 480.0, 2000.0, 2000.0, 16.0);
    assert!(w <= 640.0 - 32.0 + 1.0);
    assert!(h <= 480.0 - 32.0 + 1.0);
    // Tiny viewport guard: still usable minimums.
    let (w, h) = clamp_modal_size(100.0, 100.0, 2000.0, 2000.0, 16.0);
    assert!(w >= 240.0_f32.min(100.0));
    assert!(h >= 180.0_f32.min(100.0));
}

#[test]
fn truncate_breadcrumbs_keeps_last_segment() {
    let segs = vec![
        "home".into(),
        "src".into(),
        "editor".into(),
        "view.rs".into(),
    ];
    let out = truncate_breadcrumbs(&segs, 15);
    assert_eq!(out.last(), Some(&"view.rs".to_string()));
    assert!(out.iter().any(|s| s == "…"));
    // Wide budget: nothing collapsed.
    let wide = truncate_breadcrumbs(&segs, 1000);
    assert_eq!(wide, segs);
    // Single segment: kept whole.
    let one = truncate_breadcrumbs(&["only.rs".into()], 5);
    assert_eq!(one, vec!["only.rs"]);
    // Empty input.
    assert!(truncate_breadcrumbs(&[], 100).is_empty());
}

#[test]
fn status_bar_tiers() {
    assert!(!status_bar_cell_visible(StatusBarCell::Encoding, 600.0));
    assert!(status_bar_cell_visible(StatusBarCell::Encoding, 900.0));
    assert!(!status_bar_cell_visible(StatusBarCell::Indentation, 600.0));
    assert!(status_bar_cell_visible(StatusBarCell::Indentation, 700.0));
    assert!(status_bar_cell_visible(StatusBarCell::Mode, 100.0));
}
