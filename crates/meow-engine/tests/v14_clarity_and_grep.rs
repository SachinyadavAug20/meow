//! V14.0 WCAG contrast audit and Live Grep `.meow/` exclusion proof tests.

use meow_core::theme::all_presets;
use meow_engine::grep::LiveGrep;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn srgb_luminance(rgb: u32) -> f64 {
    let ch = |shift: u32| {
        let v = ((rgb >> shift) & 0xFF) as f64 / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * ch(16) + 0.7152 * ch(8) + 0.0722 * ch(0)
}

fn wcag_contrast(fg: u32, bg: u32) -> f64 {
    let (a, b) = (srgb_luminance(fg), srgb_luminance(bg));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn wcag_contrast_midnight_and_github_light() {
    for id in ["meow-midnight", "github-light"] {
        let t = all_presets()
            .into_iter()
            .find(|x| x.id == id)
            .unwrap_or_else(|| panic!("missing theme {id}"));

        let primary_app = wcag_contrast(t.fg_primary, t.bg_app);
        let primary_panel = wcag_contrast(t.fg_primary, t.bg_panel);
        let accent_fg_ratio = wcag_contrast(t.cursor_text, t.accent);
        let muted_panel = wcag_contrast(t.fg_muted, t.bg_panel);
        let muted_app = wcag_contrast(t.fg_muted, t.bg_app);

        assert!(
            primary_app >= 4.5 && primary_panel >= 4.5,
            "{id} fg_primary contrast too low: app={primary_app:.2} panel={primary_panel:.2}"
        );
        assert!(
            accent_fg_ratio >= 4.5,
            "{id} cursor_text on accent contrast too low: {accent_fg_ratio:.2}"
        );
        assert!(
            muted_panel >= 4.5 && muted_app >= 4.5,
            "{id} fg_muted contrast too low: app={muted_app:.2} panel={muted_panel:.2}"
        );
    }
}

#[test]
fn live_grep_excludes_meow_internal_sessions_dir() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("meow_v14_grep_{nanos}"));
    fs::create_dir_all(dir.join(".meow/sessions")).unwrap();
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(
        dir.join(".meow/sessions/luna-000000.json"),
        "    \"content\": \"UNIQUE_V14_GREP_NEEDLE\"\n",
    )
    .unwrap();
    fs::write(
        dir.join("src/main.rs"),
        "fn main() { let _ = \"UNIQUE_V14_GREP_NEEDLE\"; }\n",
    )
    .unwrap();

    let mut grep = LiveGrep::new(&dir);
    grep.set_query("UNIQUE_V14_GREP_NEEDLE".into());
    grep.search();

    let _ = fs::remove_dir_all(&dir);
    assert_eq!(grep.matches.len(), 1, "expected only src/main.rs match");
    assert!(grep.matches[0].path.ends_with("src/main.rs"));
}
