//! V11.0 Feature Video 05: Full Luna AI workflow
//! (`@focus` mention picker → Shift+Enter multi-line prompt → Thinking block →
//! compact & expanded tool trace → streamed Markdown table + code fence →
//! PendingDiff card → Skills marketplace → Settings carets).

use super::{sleep_ms, with_view};
use crate::focus_stack::UiLayer;
use crate::luna::dock_tabs::LunaTab;
use crate::luna::state::LunaInputField;
use crate::view::EditorView;
use gpui::{AsyncApp, WeakEntity};
use meow_core::luna::{ContextPill, ContextPillKind};
use meow_engine::luna::{ChatMessage, ContentPart, PendingDiff, Role, ToolTraceEntry};
use std::path::PathBuf;

/// `05_luna_ai_full_workflow.mp4` (~18s).
pub(super) async fn run_feat_05_luna(this: &WeakEntity<EditorView>, cx: &mut AsyncApp) {
    if !with_view(this, cx, |v, c| {
        v.session.workspace.home_screen = false;
        v.open_file(PathBuf::from("crates/meow-ui/src/focus_stack.rs"), c);
        v.luna_ui.luna_open = true;
        v.luna_ui.tab = LunaTab::Chat;
        v.luna_ui.settings_open = false;
        v.luna_ui.traces_expanded = false;
        v.luna_ui.pending_diff = None;
        v.luna_ui.chat_input.clear();
        v.luna_ui.composer_cursor = 0;
        v.luna.session.messages.clear();
        v.luna.tool_traces.clear();
        v.focus_luna_pane();
        v.reset_composer_blink(c);
    }) {
        return;
    }
    sleep_ms(cx, 500).await;

    // 1. `@focus` live file mention picker.
    for ch in "@focus".chars() {
        with_view(this, cx, |v, _| {
            v.luna_ui.chat_input.push(ch);
            v.luna_ui.composer_cursor = v.luna_ui.chat_input.chars().count();
            v.luna_ui.mention_query = Some(v.luna_ui.chat_input[1..].to_string());
            v.luna_ui.mention_selected = 0;
        });
        sleep_ms(cx, 95).await;
    }
    sleep_ms(cx, 650).await;

    // Attach pill & type multi-line prompt with Shift+Enter.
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
    let prompt = "Summarize FocusStack routing\nInclude status pills & Esc rules";
    for ch in prompt.chars() {
        with_view(this, cx, |v, _| {
            v.luna_ui.chat_input.push(ch);
            v.luna_ui.composer_cursor = v.luna_ui.chat_input.chars().count();
            v.luna_ui.composer_blink_on = true;
        });
        sleep_ms(cx, if ch == '\n' { 240 } else { 28 }).await;
    }
    sleep_ms(cx, 500).await;

    // 2. Submit → compact tool traces + Thinking block.
    with_view(this, cx, |v, _| {
        let user_text = std::mem::take(&mut v.luna_ui.chat_input);
        v.luna_ui.composer_cursor = 0;
        v.luna_ui.context.clear();
        v.luna
            .session
            .messages
            .push(ChatMessage::text(Role::User, user_text));
        v.luna.tool_traces = vec![
            ToolTraceEntry {
                tool: "read_file".into(),
                summary: "focus_stack.rs".into(),
                arguments: "path=crates/meow-ui/src/focus_stack.rs".into(),
                output_preview: "276 lines".into(),
                ok: true,
            },
            ToolTraceEntry {
                tool: "read_file".into(),
                summary: "status_bar.rs".into(),
                arguments: "path=crates/meow-ui/src/status_bar.rs".into(),
                output_preview: "280 lines".into(),
                ok: true,
            },
            ToolTraceEntry {
                tool: "search_workspace".into(),
                summary: "focus_stack.top()".into(),
                arguments: "pattern=focus_stack.top".into(),
                output_preview: "14 matches".into(),
                ok: true,
            },
        ];
    });
    sleep_ms(cx, 950).await;

    // Expand tool traces so viewer sees OK rows.
    with_view(this, cx, |v, _| {
        v.luna_ui.traces_expanded = true;
    });
    sleep_ms(cx, 1200).await;

    // 3. Stream Thinking block + Markdown table + Rust code fence.
    let reply = "Unified **FocusStack** summary:\n\n\
| Layer | Status Pill | Esc |\n\
| --- | --- | --- |\n\
| `Editor` | `NORMAL` | Base |\n\
| `GitCommit` | `GIT` | Pop |\n\
| `CommandRunner` | `RUNNER` | Pop |\n\n\
```rust\n\
pub fn top(&self) -> UiLayer {\n\
    *self.stack.last().unwrap_or(&UiLayer::Editor)\n\
}\n\
```";
    with_view(this, cx, |v, _| {
        v.luna.session.messages.push(ChatMessage {
            role: Role::Assistant,
            parts: vec![
                ContentPart::Thinking(
                    "Checking FocusStack::breadcrumb_label and LIFO Esc behavior across all 27 layers.".into(),
                ),
                ContentPart::Text(String::new()),
            ],
            tool_calls: Vec::new(),
            tool_call_id: None,
            tool_name: None,
        });
    });
    let mut built = String::new();
    for chunk in reply.split_inclusive(' ') {
        built.push_str(chunk);
        let snap = built.clone();
        with_view(this, cx, |v, _| {
            if let Some(last) = v.luna.session.messages.last_mut()
                && let Some(ContentPart::Text(t)) = last.parts.last_mut()
            {
                *t = snap;
            }
        });
        sleep_ms(cx, 48).await;
    }
    sleep_ms(cx, 900).await;

    // 4. Show PendingDiff accept/reject review card.
    with_view(this, cx, |v, _| {
        v.luna_ui.pending_diff = Some(PendingDiff {
            path: PathBuf::from("crates/meow-ui/src/focus_stack.rs"),
            old_content: "pub fn top(&self) -> UiLayer {\n    self.stack[0]\n}\n".into(),
            new_content: "pub fn top(&self) -> UiLayer {\n    *self.stack.last().unwrap_or(&UiLayer::Editor)\n}\n".into(),
            diff: "--- a/focus_stack.rs\n+++ b/focus_stack.rs\n@@ -1,3 +1,3 @@\n pub fn top(&self) -> UiLayer {\n-    self.stack[0]\n+    *self.stack.last().unwrap_or(&UiLayer::Editor)\n }\n".into(),
            node_id: Some("v11-diff".into()),
        });
    });
    sleep_ms(cx, 1700).await;

    // 5. Switch to Skills tab (LUNA · SKILLS) and filter `rust`.
    with_view(this, cx, |v, c| {
        v.luna_ui.pending_diff = None;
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
        sleep_ms(cx, 140).await;
    }
    sleep_ms(cx, 1100).await;

    // 6. Open Settings briefly to verify crisp carets & contrast.
    with_view(this, cx, |v, c| {
        v.luna_ui.tab = LunaTab::Chat;
        v.luna_ui.settings_open = true;
        v.luna_ui.settings_focus = 0;
        v.luna_ui.settings_model = "gpt-4o-mini".into();
        v.luna_ui.settings_base_url = "https://api.openai.com/v1".into();
        v.luna_ui.settings_api_key_env = "OPENAI_API_KEY".into();
        v.focus_stack.push(UiLayer::LunaSettings);
        v.reset_composer_blink(c);
    });
    sleep_ms(cx, 1600).await;
}
