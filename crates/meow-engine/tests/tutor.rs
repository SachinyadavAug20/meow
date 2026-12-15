use meow_core::Buffer;
use meow_engine::NVIM_TUTOR_TEXT;

/// The full Neovim Tutor (Lessons 0–7 + summaries) must be embedded in full.
#[test]
fn tutor_text_contains_all_lessons() {
    let text = NVIM_TUTOR_TEXT;

    // Every lesson section header is present.
    for n in 1..=7 {
        assert!(
            text.contains(&format!("Lesson {n}")),
            "missing 'Lesson {n}' header"
        );
    }

    // Lesson 1.x through 7.x section headers are all present.
    for section in [
        "1.1", "1.2", "1.3", "1.4", "1.5", "1.6", "2.1", "2.2", "2.3", "2.4", "2.5", "2.6", "2.7",
        "3.1", "3.2", "3.3", "3.4", "4.1", "4.2", "4.3", "4.4", "5.1", "5.2", "5.3", "5.4", "6.1",
        "6.2", "6.3", "6.4", "6.5", "7.1", "7.2", "7.3",
    ] {
        assert!(text.contains(section), "missing tutor section '{section}'");
    }

    // Every lesson summary and the conclusion are present.
    for n in 1..=7 {
        assert!(
            text.contains(&format!("Lesson {n} Summary")),
            "missing 'Lesson {n} Summary'"
        );
    }
    assert!(text.contains("Conclusion"));
    assert!(text.contains("Happy editing!"));
}

/// The dedup predicate used when opening the Tutor: searching open buffers for
/// one titled `"Tutor"` must find the first match, so opening the Tutor twice
/// reuses a single tab rather than duplicating it.
#[test]
fn tutor_dedup_finds_first_tutor_tab() {
    let mut buf_a = Buffer::empty();
    buf_a.display_title = Some("Tutor".to_string());
    let buf_b = Buffer::empty();
    let buf_c = Buffer::empty();

    let buffers = vec![buf_a, buf_b, buf_c];
    let tutor_idx = buffers.iter().position(|b| b.title() == "Tutor");
    assert_eq!(tutor_idx, Some(0));
}
