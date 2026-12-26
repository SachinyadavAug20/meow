//! Regression tests for V8.0 UTF-8 and Markdown smart-enter edge cases.

use meow_core::{Language, enter_rules::smart_enter};

#[test]
fn smart_enter_handles_utf8_task_list_and_unclosed_bracket_without_panic() {
    // Multi-byte UTF-8 inside task checkbox: `- [🚀] task` -> continues list.
    let res = smart_enter(Language::Markdown, 0, 10, Some('k'), None, "- [🚀] task");
    assert!(res.is_some());

    // `- [x]` without trailing space must never slice out of bounds.
    let _ = smart_enter(Language::Markdown, 0, 5, Some(']'), None, "- [x]");
}
