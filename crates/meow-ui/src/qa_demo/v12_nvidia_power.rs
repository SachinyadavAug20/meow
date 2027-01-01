//! V12.0 Videos 02 & 03:
//! - `v12_02_luna_nvidia`: REAL live NVIDIA NIM inference (zero simulated replies!).
//! - `v12_03_power_workflow`: fast continuous developer flow (Fuzzy, Grep, Split, Git, Runner, Preview, Themes).

use super::{sleep_ms, with_view};
use crate::focus_stack::UiLayer;
use crate::luna::composer_input::send_luna_message;
use crate::luna::dock_tabs::LunaTab;
use crate::luna::state::LunaInputField;
use crate::view::EditorView;
use gpui::{AsyncApp, WeakEntity};
use meow_core::Mode;
use meow_core::buffer_kind::PreviewMode;
use meow_core::luna::{ContextPill, ContextPillKind};
use meow_engine::grep::LiveGrep;
use std::path::PathBuf;

/// `02_luna_ai_live_nvidia.mp4` — REAL live NVIDIA NIM turn via child-process env.
pub(super) async fn run_v12_02_luna_nvidia(this: &WeakEntity<EditorView>, cx: &mut AsyncApp) {
    if !with_view(this, cx, |v, c| {
        v.session.workspace.home_screen = false;
        v.open_file(PathBuf::from("crates/meow-ui/src/focus_stack.rs"), c);
        v.luna_ui.luna_open = true;
        v.luna_ui.tab = LunaTab::Chat;
        v.luna_ui.settings_open = false;
        v.luna_ui.chat_pinned_to_bottom = true;
        v.luna_ui.chat_input.clear();
        v.luna_ui.composer_cursor = 0;
        v.luna.session.messages.clear();
        v.luna.tool_traces.clear();
        v.focus_luna_pane();
        v.reset_composer_blink(c);
    }) {
        return;
    }
    sleep_ms(cx, 300).await;

    // Type `@focus` to open the live workspace file picker.
    for ch in "@focus".chars() {
        with_view(this, cx, |v, _| {
            v.luna_ui.chat_input.push(ch);
            v.luna_ui.composer_cursor = v.luna_ui.chat_input.chars().count();
            v.luna_ui.mention_query = Some(v.luna_ui.chat_input[1..].to_string());
            v.luna_ui.mention_selected = 0;
        });
        sleep_ms(cx, 95).await;
    }
    sleep_ms(cx, 450).await;

    // Select focus_stack.rs pill & type a real developer prompt.
    with_view(this, cx, |v, _| {
        v.luna_ui.mention_query = None;
        v.luna_ui.chat_input.clear();
        v.luna_ui.composer_cursor = 0;
        v.luna_ui.context.push(ContextPill {
            path: "crates/meow-ui/src/focus_stack.rs".into(),
            line_range: None,
            kind: ContextPillKind::File,
            pinned: false,
        });
    });
    let prompt = "Summarize every UiLayer and its Esc behavior in a short Markdown table, plus a 3-line Rust snippet.";
    for ch in prompt.chars() {
        with_view(this, cx, |v, _| {
            v.luna_ui.chat_input.push(ch);
            v.luna_ui.composer_cursor = v.luna_ui.chat_input.chars().count();
            v.luna_ui.composer_blink_on = true;
        });
        sleep_ms(cx, 26).await;
    }
    sleep_ms(cx, 250).await;

    // Dispatch REAL live turn to NVIDIA NIM!
    with_view(this, cx, |v, c| {
        send_luna_message(v, c);
    });

    // Poll until live stream completes (max 32s), keeping chat pinned to bottom.
    let mut waited_ms = 0u64;
    let mut seen_streaming = false;
    while waited_ms < 32_000 {
        sleep_ms(cx, 200).await;
        waited_ms += 200;
        let mut done = false;
        let ok = with_view(this, cx, |v, _| {
            if v.luna.streaming {
                seen_streaming = true;
                v.luna_ui.chat_pinned_to_bottom = true;
                v.luna_ui.chat_scroll.scroll_to_bottom();
            } else if seen_streaming || waited_ms >= 3_000 {
                done = !v.luna.session.messages.is_empty();
            }
        });
        if !ok || (done && waited_ms > 2_500) {
            break;
        }
    }
    // Briefly show Skills tab filtering `rust`.
    with_view(this, cx, |v, c| {
        v.luna_ui.tab = LunaTab::Skills;
        v.luna_ui.skills_search.clear();
        v.luna_ui.focused_luna_field = Some(LunaInputField::SkillsSearch);
        v.luna_ui.composer_focused = false;
        v.focus_stack.push(UiLayer::LunaSkillsSearch);
        v.reset_composer_blink(c);
    });
    for ch in "rust".chars() {
        with_view(this, cx, |v, _| {
            v.luna_ui.skills_search.push(ch);
            v.luna_ui.composer_blink_on = true;
        });
        sleep_ms(cx, 120).await;
    }
    sleep_ms(cx, 450).await;
}

/// `03_power_workflow_git_grep_split_themes.mp4` (~19s, zero dead pauses!).
pub(super) async fn run_v12_03_power_workflow(this: &WeakEntity<EditorView>, cx: &mut AsyncApp) {
    // 1. Fuzzy Finder live typing.
    if !with_view(this, cx, |v, c| {
        v.session.workspace.home_screen = false;
        v.session.workspace.sidebar_open = true;
        v.open_file(PathBuf::from("crates/meow-ui/src/view.rs"), c);
        v.session.vim.mode = Mode::FilePicker;
        v.session.vim.command_buf.clear();
        v.session.vim.file_picker_selected = 0;
    }) {
        return;
    }
    for ch in "focus".chars() {
        with_view(this, cx, |v, _| {
            v.session.vim.command_buf.push(ch);
        });
        sleep_ms(cx, 110).await;
    }
    with_view(this, cx, |v, _| {
        v.session.vim.file_picker_selected = 1;
    });
    sleep_ms(cx, 250).await;

    // 2. Live Grep live typing & preview.
    with_view(this, cx, |v, _| {
        v.session.vim.mode = Mode::LiveGrep;
        v.session.vim.command_buf.clear();
        let root = v.session.workspace.root_dir.clone().unwrap_or_default();
        v.session.grep = Some(LiveGrep::new(&root));
    });
    for ch in "FocusStack".chars() {
        with_view(this, cx, |v, _| {
            if let Some(g) = v.session.grep.as_mut() {
                let mut q = g.query.clone();
                q.push(ch);
                g.set_query(q);
                g.search();
            }
        });
        sleep_ms(cx, 95).await;
    }
    sleep_ms(cx, 350).await;

    // 3. Split Editor side-by-side + focus switch + smooth scroll.
    with_view(this, cx, |v, c| {
        v.session.vim.mode = Mode::Normal;
        v.open_file(PathBuf::from("crates/meow-ui/src/focus_stack.rs"), c);
        let idx = v.session.workspace.active_buffer;
        let count = v.session.workspace.buffers.len();
        v.split.toggle(idx, count);
        if v.split.enabled {
            v.focus_secondary_pane();
        }
    });
    for _ in 0..8 {
        with_view(this, cx, |v, _| {
            v.split.secondary_scroll_row = v.split.secondary_scroll_row.saturating_add(2);
        });
        sleep_ms(cx, 140).await;
    }
    with_view(this, cx, |v, _| {
        v.focus_editor_pane();
    });
    sleep_ms(cx, 300).await;

    // 4. Source Control (GIT pill) + commit typing (single left sidebar).
    with_view(this, cx, |v, c| {
        v.split.enabled = false;
        v.session.workspace.sidebar_open = false;
        v.session.workspace.outline_open = false;
        v.git_sidebar.open = true;
        v.focus_git_commit(c);
        v.refresh_git_snapshot(c);
    });
    for ch in "feat: smart enter & live nim".chars() {
        with_view(this, cx, |v, _| {
            v.git_sidebar.commit_input.push(ch);
            v.luna_ui.composer_blink_on = true;
        });
        sleep_ms(cx, 48).await;
    }
    sleep_ms(cx, 300).await;

    // 5. Command Runner (RUNNER pill) executing real command.
    with_view(this, cx, |v, c| {
        v.runner.open = true;
        v.runner.set_active_input(String::new());
        v.focus_command_runner(c);
    });
    let cmd = "echo \"meow v12 ready\"";
    for ch in cmd.chars() {
        with_view(this, cx, |v, _| {
            let mut s = v.runner.active_input();
            s.push(ch);
            v.runner.set_active_input(s);
        });
        sleep_ms(cx, 45).await;
    }
    with_view(this, cx, |v, c| {
        crate::runner_commands::run_command(v, cmd.to_string(), c);
    });
    sleep_ms(cx, 750).await;

    // 6. Markdown Preview smooth scroll.
    with_view(this, cx, |v, c| {
        v.runner.open = false;
        v.git_sidebar.open = false;
        v.focus_editor_pane();
        v.open_file(PathBuf::from("README.md"), c);
        v.set_preview_mode(PreviewMode::Preview, c);
        v.sync_preview_state(c);
    });
    sleep_ms(cx, 400).await;
    for _ in 0..10 {
        with_view(this, cx, |v, c| {
            v.scroll_preview_by(110.0, c);
        });
        sleep_ms(cx, 170).await;
    }

    // 7. Live Dark <-> Light <-> Tokyo Night <-> Dark theme cycling.
    with_view(this, cx, |v, c| {
        v.open_file(PathBuf::from("crates/meow-ui/src/view.rs"), c);
    });
    for tid in [
        "meow-midnight",
        "github-light",
        "tokyo-night-storm",
        "meow-midnight",
    ] {
        with_view(this, cx, |v, _| {
            v.theme_engine.switch(tid);
            v.theme = v.theme_engine.current_theme().clone();
        });
        sleep_ms(cx, 550).await;
    }
}
