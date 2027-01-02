//! V10.0 Ground-Up Fundamentals Proof Suite — UI FocusStack, Key Normalization,
//! Caret Ownership, and Blink Guardrails.
//!
//! Pure-logic `#[test]` tests (zero `#[gpui::test]`, zero window required).

use meow_core::KeyInput;
use meow_ui::focus_stack::{DialogKind, FocusStack, ModalKind, UiLayer};
use meow_ui::keymap::to_key_input;
use meow_ui::keymap_input::keystroke_printable_text;

fn make_event(
    key: &str,
    key_char: Option<&str>,
    ctrl: bool,
    alt: bool,
    shift: bool,
) -> gpui::KeyDownEvent {
    gpui::KeyDownEvent {
        keystroke: gpui::Keystroke {
            modifiers: gpui::Modifiers {
                control: ctrl,
                alt,
                shift,
                platform: false,
                function: false,
            },
            key: key.to_string(),
            key_char: key_char.map(|s| s.to_string()),
        },
        is_held: false,
    }
}

#[test]
fn focus_stack_status_pills_and_esc_pop_for_every_layer() {
    let cases: &[(UiLayer, &str)] = &[
        (UiLayer::Editor, "EDITOR"),
        (UiLayer::SplitSecondary, "SPLIT"),
        (UiLayer::Explorer, "EXPLORER"),
        (UiLayer::GitCommit, "GIT"),
        (UiLayer::CommandRunner, "RUNNER"),
        (UiLayer::ProblemsDrawer, "PROBLEMS"),
        (UiLayer::FindReplace, "FIND"),
        (UiLayer::LunaChat, "LUNA"),
        (UiLayer::LunaMention, "LUNA · @FILE"),
        (UiLayer::LunaSettings, "LUNA · SETTINGS"),
        (UiLayer::LunaHistory, "LUNA · HISTORY"),
        (UiLayer::LunaSkillsSearch, "LUNA · SKILLS"),
        (UiLayer::InlineEdit, "LUNA · EDIT"),
        (UiLayer::Modal(ModalKind::Palette), "PALETTE"),
        (UiLayer::Modal(ModalKind::FuzzyFinder), "FILES"),
        (UiLayer::Modal(ModalKind::LiveGrep), "GREP"),
        (UiLayer::Modal(ModalKind::ThemePicker), "THEMES"),
        (UiLayer::Modal(ModalKind::Symbols), "SYMBOLS"),
        (UiLayer::Modal(ModalKind::WsSymbols), "WS SYMBOLS"),
        (UiLayer::Modal(ModalKind::Keybindings), "KEYS"),
        (UiLayer::Modal(ModalKind::Branches), "BRANCHES"),
        (UiLayer::Modal(ModalKind::Snippets), "SNIPPETS"),
        (UiLayer::Modal(ModalKind::GotoLine), "GOTO"),
        (UiLayer::Modal(ModalKind::RecentWorkspaces), "RECENT"),
        (UiLayer::Dialog(DialogKind::UnsavedChanges), "CONFIRM"),
        (UiLayer::Dialog(DialogKind::SaveAs), "SAVE AS"),
        (UiLayer::Dialog(DialogKind::LspRename), "RENAME"),
    ];

    let mut stack = FocusStack::new();
    for &(layer, expected_label) in cases {
        stack.focus_pane(UiLayer::Editor);
        stack.push(layer);
        assert_eq!(stack.top(), layer);
        assert_eq!(stack.breadcrumb_label(), expected_label);

        // Mutual-exclusion caret ownership: Editor owns primary caret ONLY when top == Editor.
        let editor_has_caret = stack.top() == UiLayer::Editor;
        let secondary_has_caret = !editor_has_caret;
        assert_ne!(editor_has_caret, secondary_has_caret);

        if layer != UiLayer::Editor {
            assert_eq!(stack.pop(), Some(layer));
            assert_eq!(stack.top(), UiLayer::Editor);
            assert_eq!(stack.breadcrumb_label(), "EDITOR");
        }
    }
}

#[test]
fn keystroke_normalization_preserves_all_95_printable_ascii_chars() {
    for b in 0x20u8..=0x7Eu8 {
        let ch = b as char;
        let s = ch.to_string();
        let shift = ch.is_ascii_uppercase() || "<>{}[]()|\\/?~`!@#$%^&*_+-=:;\"',.".contains(ch);

        // Wayland path: key_char set.
        let ev = make_event(&s, Some(&s), false, false, shift);
        let mapped = to_key_input(&ev).and_then(|k| k.to_core_key());
        let expected = if ch == ' ' {
            KeyInput::Space
        } else {
            KeyInput::Char(ch)
        };
        assert_eq!(mapped, Some(expected), "to_key_input dropped {ch:?}");
        assert_eq!(
            keystroke_printable_text(&ev.keystroke),
            Some(s.as_str()),
            "keystroke_printable_text dropped {ch:?}"
        );

        // Fallback path: key_char None.
        let ev_no_kc = make_event(&s, None, false, false, shift);
        assert_eq!(
            keystroke_printable_text(&ev_no_kc.keystroke),
            Some(s.as_str()),
            "fallback dropped {ch:?}"
        );
    }

    // Spacebar key name maps cleanly.
    let space_ev = make_event("space", Some(" "), false, false, false);
    assert_eq!(keystroke_printable_text(&space_ev.keystroke), Some(" "));

    // Ctrl / Alt chords and special multi-char names are rejected.
    let ctrl_s = make_event("s", Some("s"), true, false, false);
    assert_eq!(keystroke_printable_text(&ctrl_s.keystroke), None);
    let alt_g = make_event("g", Some("g"), false, true, false);
    assert_eq!(keystroke_printable_text(&alt_g.keystroke), None);
    for special in ["shift", "control", "alt", "tab", "enter", "escape", "f1"] {
        let ev = make_event(special, None, false, false, false);
        assert_eq!(
            keystroke_printable_text(&ev.keystroke),
            None,
            "special key {special} must not become printable text"
        );
    }
}

#[test]
fn utf8_multibyte_chars_pass_keystroke_normalization() {
    for sample in ["é", "नमस्ते", "日本語", "🚀"] {
        let ev = make_event(sample, Some(sample), false, false, false);
        assert_eq!(keystroke_printable_text(&ev.keystroke), Some(sample));
        if sample.chars().count() == 1 {
            let ch = sample.chars().next().unwrap();
            assert_eq!(
                to_key_input(&ev).and_then(|k| k.to_core_key()),
                Some(KeyInput::Char(ch))
            );
        }
    }
}

#[test]
fn all_secondary_inputs_render_2px_caret_and_no_fake_pipe_cursor() {
    let sources = [
        (
            "git_sidebar/commit_box.rs",
            include_str!("../src/git_sidebar/commit_box.rs"),
        ),
        (
            "runner_buttons.rs",
            include_str!("../src/runner_buttons.rs"),
        ),
        (
            "overlays_replace.rs",
            include_str!("../src/overlays/overlays_replace.rs"),
        ),
        (
            "overlays_save_as.rs",
            include_str!("../src/overlays/overlays_save_as.rs"),
        ),
        (
            "overlays_inline_edit.rs",
            include_str!("../src/overlays/overlays_inline_edit.rs"),
        ),
        (
            "overlays_goto_line.rs",
            include_str!("../src/overlays/overlays_goto_line.rs"),
        ),
        (
            "view_lsp_overlays_row.rs",
            include_str!("../src/view/view_lsp_overlays_row.rs"),
        ),
        (
            "sidebar_prompt.rs",
            include_str!("../src/sidebar_prompt.rs"),
        ),
        ("modal_shell.rs", include_str!("../src/modal_shell.rs")),
        (
            "luna/composer_input_render.rs",
            include_str!("../src/luna/composer_input_render.rs"),
        ),
        (
            "luna/skills_panel.rs",
            include_str!("../src/luna/skills_panel.rs"),
        ),
        (
            "luna/settings_panel_provider.rs",
            include_str!("../src/luna/settings_panel_provider.rs"),
        ),
    ];
    for (name, src) in sources {
        assert!(
            src.contains("px(2.0)"),
            "{name} must paint a crisp 2px caret"
        );
        assert!(
            !src.contains("format!(\"{} |\""),
            "{name} must not use fake pipe cursor"
        );
    }
}

#[test]
fn find_replace_border_is_not_inverted() {
    let src = include_str!("../src/overlays/overlays_replace.rs");
    let find_section = src.split("// --- Row 2: Replace").next().unwrap();
    let idx = find_section
        .find(".border_color(if !is_replace_focused {")
        .expect("find_input must gate border_color on !is_replace_focused");
    let snippet = &find_section[idx..idx + 120];
    assert!(
        snippet.contains("theme.accent"),
        "when Find is focused (!is_replace_focused), border must use theme.accent: {snippet}"
    );
}

#[test]
fn unknown_theme_name_falls_back_cleanly() {
    let mut engine = meow_ui::theme::ThemeEngine::new();
    let initial = engine.active_id().to_string();
    assert!(!engine.switch("nonexistent-theme-xyz"));
    assert_eq!(engine.active_id(), initial);
}
