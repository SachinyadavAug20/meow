//! Live-motion demo scene 4: Luna AI 50-50 dock workflow with live `@focus`
//! mention picker, blinking caret prompt typing, compact tool traces,
//! token-by-token streamed Markdown response, and Skills marketplace filtering.

use super::{sleep_ms, with_view};
use crate::luna::dock_tabs::LunaTab;
use crate::luna::state::LunaInputField;
use crate::view::EditorView;
use gpui::{AsyncApp, WeakEntity};
use meow_core::luna::{ContextPill, ContextPillKind};
use meow_engine::luna::{ChatMessage, Role, ToolTraceEntry};
use std::path::PathBuf;

/// Scene 4 (~14s): Luna AI live workflow with zero API key needed.
pub(super) async fn run_scene4_luna(this: &WeakEntity<EditorView>, cx: &mut AsyncApp) {
    if !with_view(this, cx, |v, c| {
        v.session.workspace.home_screen = false;
        v.open_file(PathBuf::from("crates/meow-ui/src/focus_stack.rs"), c);
        v.luna_ui.luna_open = true;
        v.luna_ui.tab = LunaTab::Chat;
        v.luna_ui.chat_input.clear();
        v.luna_ui.composer_cursor = 0;
        v.luna.session.messages.clear();
        v.luna.tool_traces.clear();
        v.focus_luna_pane();
        v.reset_composer_blink(c);
    }) {
        return;
    }
    sleep_ms(cx, 550).await;

    // Type `@focus` char-by-char to trigger the live workspace file mention picker.
    for ch in "@focus".chars() {
        if !with_view(this, cx, |v, _| {
            v.luna_ui.chat_input.push(ch);
            v.luna_ui.composer_cursor = v.luna_ui.chat_input.chars().count();
            v.luna_ui.composer_blink_on = true;
            if v.luna_ui.chat_input.starts_with('@') {
                v.luna_ui.mention_query = Some(v.luna_ui.chat_input[1..].to_string());
                v.luna_ui.mention_selected = 0;
            }
        }) {
            return;
        }
        sleep_ms(cx, 120).await;
    }
    sleep_ms(cx, 750).await;

    // Select focus_stack.rs as an attached context pill and clear `@focus`.
    if !with_view(this, cx, |v, _| {
        v.luna_ui.mention_query = None;
        v.luna_ui.chat_input.clear();
        v.luna_ui.composer_cursor = 0;
        v.luna_ui.context.push(ContextPill {
            path: "crates/meow-ui/src/focus_stack.rs".into(),
            line_range: None,
            kind: ContextPillKind::File,
            pinned: false,
        });
    }) {
        return;
    }
    sleep_ms(cx, 350).await;

    // Type the user prompt with visible blinking caret.
    let prompt = "Summarize UiLayer routing & Esc behavior";
    for ch in prompt.chars() {
        if !with_view(this, cx, |v, _| {
            v.luna_ui.chat_input.push(ch);
            v.luna_ui.composer_cursor = v.luna_ui.chat_input.chars().count();
            v.luna_ui.composer_blink_on = true;
        }) {
            return;
        }
        sleep_ms(cx, 48).await;
    }
    sleep_ms(cx, 450).await;

    // Submit prompt → show OpenCode-style compact tool traces one by one.
    if !with_view(this, cx, |v, _| {
        let user_text = std::mem::take(&mut v.luna_ui.chat_input);
        v.luna_ui.composer_cursor = 0;
        v.luna_ui.context.clear();
        v.luna
            .session
            .messages
            .push(ChatMessage::text(Role::User, user_text));
        v.luna.tool_traces.push(ToolTraceEntry {
            tool: "read_file".into(),
            summary: "crates/meow-ui/src/focus_stack.rs".into(),
            arguments: "path=focus_stack.rs".into(),
            output_preview: "276 lines".into(),
            ok: true,
        });
    }) {
        return;
    }
    sleep_ms(cx, 550).await;

    if !with_view(this, cx, |v, _| {
        v.luna.tool_traces.push(ToolTraceEntry {
            tool: "grep_search".into(),
            summary: "focus_stack.top()".into(),
            arguments: "pattern=focus_stack.top".into(),
            output_preview: "14 matches".into(),
            ok: true,
        });
    }) {
        return;
    }
    sleep_ms(cx, 550).await;

    // Stream a formatted Markdown response (table + Rust code fence) token-by-token.
    let reply = "Here is the unified **FocusStack** routing summary:\n\n\
| Layer | Status Pill | Esc Behavior |\n\
| --- | --- | --- |\n\
| `Editor` | `NORMAL` / `INSERT` | Base layer (kept) |\n\
| `GitCommit` | `GIT` | Pop to `Editor` |\n\
| `CommandRunner` | `RUNNER` | Pop to `Editor` |\n\
| `LunaChat` | `LUNA` | Pop to `Editor` |\n\n\
```rust\n\
pub fn top(&self) -> UiLayer {\n\
    *self.stack.last().unwrap_or(&UiLayer::Editor)\n\
}\n\
```";
    let chunks: Vec<&str> = reply.split_inclusive(' ').collect();
    let mut built = String::new();
    if !with_view(this, cx, |v, _| {
        v.luna
            .session
            .messages
            .push(ChatMessage::text(Role::Assistant, ""));
    }) {
        return;
    }
    for chunk in chunks {
        built.push_str(chunk);
        let snapshot = built.clone();
        if !with_view(this, cx, |v, _| {
            if let Some(last) = v.luna.session.messages.last_mut() {
                last.parts = vec![meow_engine::luna::ContentPart::Text(snapshot)];
            }
        }) {
            return;
        }
        sleep_ms(cx, 60).await;
    }
    sleep_ms(cx, 1100).await;

    // Switch to Skills tab and type `rust` to filter Marketplace skills live.
    if !with_view(this, cx, |v, c| {
        v.luna_ui.tab = LunaTab::Skills;
        v.luna_ui.skills_search.clear();
        v.luna_ui.focused_luna_field = Some(LunaInputField::SkillsSearch);
        v.luna_ui.composer_focused = false;
        v.focus_stack
            .push(crate::focus_stack::UiLayer::LunaSkillsSearch);
        v.reset_composer_blink(c);
    }) {
        return;
    }
    sleep_ms(cx, 450).await;
    for ch in "rust".chars() {
        if !with_view(this, cx, |v, _| {
            v.luna_ui.skills_search.push(ch);
            v.luna_ui.composer_blink_on = true;
        }) {
            return;
        }
        sleep_ms(cx, 130).await;
    }
    sleep_ms(cx, 1200).await;
}
