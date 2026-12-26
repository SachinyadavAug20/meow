//! Luna QA actions: deterministic, zero-external-server fixtures.
//!
//! Seeds realistic mock state directly into the engine's pure state (no LLM,
//! no network, no `tokio`) so `MEOW_QA_ACTION` can deterministically reach
//! each Luna dock screenshot state. The renderers in [`crate::luna`] paint
//! this state on every frame, so capturing a screenshot is enough to
//! pixel-inspect it.

use crate::luna::dock_tabs::LunaTab;
use crate::view::EditorView;
use gpui::Context;
use meow_engine::luna::{
    AgentPhase, CaptureKind, CapturedAsset, ChatMessage, ClarifyingQuestion, NodeStatus,
    PendingDiff, PlanGraph, PlanNode, Role, ToolTraceEntry,
};
use std::path::{Path, PathBuf};

impl EditorView {
    /// Apply a Luna QA action. Returns `true` when `action` was handled
    /// (so `view_qa.rs` can skip its own handling).
    pub(crate) fn apply_qa_luna_action(&mut self, action: &str, cx: &mut Context<Self>) -> bool {
        match action {
            "luna_gate" => self.qa_luna_gate(cx),
            "luna_plan" => self.qa_luna_plan(cx),
            "luna_agents" => self.qa_luna_agents(cx),
            "luna_human" => self.qa_luna_human(cx),
            "luna_diff" => self.qa_luna_diff(cx),
            "luna_media" => self.qa_luna_media(cx),
            "luna_light" => self.qa_luna_light(cx),
            "luna_chat_trace" => self.qa_luna_chat_trace(cx),
            "luna_mention" => self.qa_luna_mention(cx),
            "luna_skills" => self.qa_luna_skills(cx),
            _ => false,
        }
    }

    /// Open the Luna dock on the `Chat` tab with an active clarifying
    /// Question Gate card plus the Prompt Proxy preview bar.
    fn qa_luna_gate(&mut self, cx: &mut Context<Self>) -> bool {
        let path = PathBuf::from("crates/meow-ui/src/view.rs");
        self.open_file(path.clone(), cx);
        self.luna_ui.luna_open = true;
        self.luna_ui.tab = LunaTab::Chat;
        self.luna.control.phase = AgentPhase::Clarifying;
        let mut q = ClarifyingQuestion::required(
            "qa-gate-1",
            "Which files should the capture controls target?",
        );
        q.options = vec!["Chat tab".into(), "Media tab".into()];
        self.luna.control.questions = vec![q];
        cx.notify();
        true
    }

    /// Open the Luna dock on the `Plan` tab showing a 4-node DAG
    /// (`PASS`, `RUNNING`, `PENDING`, `BLOCKED`) plus watchdog pills.
    fn qa_luna_plan(&mut self, cx: &mut Context<Self>) -> bool {
        let path = PathBuf::from("crates/meow-ui/src/view.rs");
        self.open_file(path.clone(), cx);
        self.luna_ui.luna_open = true;
        self.luna_ui.tab = LunaTab::Plan;
        let mut graph = PlanGraph::new("Implement visual workflow capture");
        let mut n1 = PlanNode::new(
            "n1",
            "Add media capture backend",
            vec!["crates/meow-luna/src/media/".into()],
            vec![],
        );
        n1.status = NodeStatus::Pass;
        let mut n2 = PlanNode::new(
            "n2",
            "Add Media dock panel",
            vec!["crates/meow-ui/src/luna/media_panel.rs".into()],
            vec![],
        );
        n2.status = NodeStatus::Running;
        let mut n3 = PlanNode::new(
            "n3",
            "Add QA scenarios",
            vec!["scripts/visual_qa.py".into()],
            vec![],
        );
        n3.status = NodeStatus::Pending;
        let mut n4 = PlanNode::new(
            "n4",
            "Theme audit",
            vec!["crates/meow-ui/src/luna/".into()],
            vec!["n3".into()],
        );
        n4.status = NodeStatus::Blocked;
        graph.add_node(n1);
        graph.add_node(n2);
        graph.add_node(n3);
        graph.add_node(n4);
        self.luna.control.plan = Some(graph);
        // The plan is only rendered by `dock_plan` once the agent is waiting for
        // approval, so pair the graph with `AwaitingApproval` instead of leaving
        // the phase idle (which shows "No plan defined").
        self.luna.control.phase = AgentPhase::AwaitingApproval;
        cx.notify();
        true
    }

    /// Open the Luna dock on the `Agents` tab showing 2 active domain workers
    /// (`UI`, `ENGINE`) plus a live File Lock Table.
    fn qa_luna_agents(&mut self, cx: &mut Context<Self>) -> bool {
        let path = PathBuf::from("crates/meow-ui/src/view.rs");
        self.open_file(path.clone(), cx);
        self.luna_ui.luna_open = true;
        self.luna_ui.tab = LunaTab::Agents;
        let mut graph = PlanGraph::new("Run capture work");
        graph.add_node(PlanNode::new(
            "a",
            "UI media panel",
            vec!["crates/meow-ui/src/luna/media_panel.rs".into()],
            vec![],
        ));
        graph.add_node(PlanNode::new(
            "b",
            "Engine media backend",
            vec!["crates/meow-luna/src/media/capture.rs".into()],
            vec![],
        ));
        let _ = self.luna_coordinator.seed_from_plan(&graph);
        let id1 = self
            .luna_coordinator
            .assign_next(&graph)
            .expect("first worker assignment");
        let id2 = self
            .luna_coordinator
            .assign_next(&graph)
            .expect("second worker assignment");
        // Populate the live File Lock Table so the lock panel paints something.
        let table = self.luna_coordinator.lock_table();
        let mut locks = table.lock().unwrap();
        let _ = locks.acquire_write(
            id1,
            Path::new("crates/meow-ui/src/luna/media_panel.rs"),
            None,
        );
        let _ = locks.acquire_write(
            id2,
            Path::new("crates/meow-luna/src/media/capture.rs"),
            None,
        );
        drop(locks);
        cx.notify();
        true
    }

    /// Open the Luna dock on the `Human` tab showing the indexed Obsidian
    /// voice skill plus an editable GitHub PR reply draft.
    fn qa_luna_human(&mut self, cx: &mut Context<Self>) -> bool {
        let path = PathBuf::from("crates/meow-ui/src/view.rs");
        self.open_file(path.clone(), cx);
        self.luna_ui.luna_open = true;
        self.luna_ui.tab = LunaTab::Human;
        self.luna_ui.human_pr_draft =
            "Thanks for the review! I’ve addressed the inline comments and \
             added a CHANGELOG entry. The capture controls now emit PR-ready \
             Markdown via Luna’s Visual Workflow Capture tool.\n\ncc @reviewer"
                .to_string();
        cx.notify();
        true
    }

    /// Open the Luna dock showing a live `PendingDiff` approval card with
    /// `+`/`-` diff lines and Watchdog badges (QA scenario 28_luna_diff).
    fn qa_luna_diff(&mut self, cx: &mut Context<Self>) -> bool {
        let path = PathBuf::from("crates/meow-ui/src/view.rs");
        self.open_file(path.clone(), cx);
        self.luna_ui.luna_open = true;
        self.luna_ui.tab = crate::luna::dock_tabs::LunaTab::Chat;
        self.luna_ui.pending_diff = Some(PendingDiff {
            path: PathBuf::from("crates/meow-ui/src/view.rs"),
            old_content: "fn render_overlays(\n    &mut self,\n    window: &mut Window,\n)\n{\n    div()\n}\n".to_string(),
            new_content: "fn render_overlays(\n    &mut self,\n    window: &mut Window,\n    cx: &mut Context<Self>,\n)\n{\n    div()\n    .child(render_find_replace_bar(self, theme))\n}\n".to_string(),
            diff: "--- a/crates/meow-ui/src/view.rs\n+++ b/crates/meow-ui/src/view.rs\n@@ -1,4 +1,5 @@\n fn render_overlays(\n     &mut self,\n     window: &mut Window,\n+    cx: &mut Context<Self>,\n )\n {\n     div()\n+    .child(render_find_replace_bar(self, theme))\n }\n".to_string(),
            node_id: Some("qa-diff-1".to_string()),
        });
        cx.notify();
        true
    }

    /// Open the Luna dock on the `Media` tab (QA scenario 26_luna_media).
    fn qa_luna_media(&mut self, cx: &mut Context<Self>) -> bool {
        let path = PathBuf::from("crates/meow-ui/src/view.rs");
        self.open_file(path.clone(), cx);
        self.luna_ui.luna_open = true;
        self.luna_ui.tab = LunaTab::Media;
        // Seed two realistic mock captures so the Media gallery (26_luna_media)
        // visually verifies the capture cards: `Attach to Proxy`, `Copy PR MD`,
        // and `Open`.
        self.luna_ui.media_captures.push(CapturedAsset {
            path: PathBuf::from("docs/screenshots/home.png"),
            kind: CaptureKind::Screenshot,
            width: Some(1280),
            height: Some(800),
            size_bytes: 245_000,
        });
        self.luna_ui.media_captures.push(CapturedAsset {
            path: PathBuf::from("docs/screenshots/28_luna_diff.png"),
            kind: CaptureKind::Screenshot,
            width: Some(1440),
            height: Some(900),
            size_bytes: 512_000,
        });
        cx.notify();
        true
    }

    /// Open the Luna dock under the GitHub Light theme (QA scenario 27_luna_light).
    fn qa_luna_light(&mut self, cx: &mut Context<Self>) -> bool {
        let path = PathBuf::from("crates/meow-ui/src/view.rs");
        self.open_file(path.clone(), cx);
        self.luna_ui.luna_open = true;
        self.luna_ui.tab = LunaTab::Chat;
        self.theme_engine.switch("github-light");
        self.theme = self.theme_engine.current_theme().clone();
        cx.notify();
        true
    }

    /// Seed an active Luna chat with a Markdown table, code fence, and inline
    /// OpenCode tool traces (QA scenario 37_luna_chat_trace).
    fn qa_luna_chat_trace(&mut self, cx: &mut Context<Self>) -> bool {
        self.open_file(PathBuf::from("crates/meow-ui/src/view.rs"), cx);
        self.luna_ui.luna_open = true;
        self.luna_ui.tab = LunaTab::Chat;
        self.luna.session.messages = vec![
            ChatMessage::text(Role::User, "Summarize `FocusStack` and its layers."),
            ChatMessage::text(
                Role::Assistant,
                "Here is the unified layer routing summary:\n\n\
                 | Layer | Purpose | Esc Behavior |\n\
                 | --- | --- | --- |\n\
                 | `Editor` | Primary code canvas | Base layer (kept) |\n\
                 | `LunaChat` | AI dock composer | Pop to `Editor` |\n\
                 | `Modal` | Command sheets | Pop to previous |\n\n\
                 ```rust\n\
                 let top = view.focus_stack.top();\n\
                 ```",
            ),
        ];
        self.luna.tool_traces = vec![
            ToolTraceEntry {
                tool: "read_file".into(),
                summary: "crates/meow-ui/src/focus_stack.rs".into(),
                arguments: "path=focus_stack.rs".into(),
                output_preview: "160 lines".into(),
                ok: true,
            },
            ToolTraceEntry {
                tool: "grep_search".into(),
                summary: "focus_stack.top()".into(),
                arguments: "pattern=focus_stack.top".into(),
                output_preview: "12 matches".into(),
                ok: true,
            },
        ];
        self.focus_luna_pane();
        cx.notify();
        true
    }

    /// Seed Luna chat with `@` file mention picker open above composer (38_luna_mention).
    fn qa_luna_mention(&mut self, cx: &mut Context<Self>) -> bool {
        self.open_file(PathBuf::from("crates/meow-ui/src/view.rs"), cx);
        self.luna_ui.luna_open = true;
        self.luna_ui.tab = LunaTab::Chat;
        self.luna_ui.chat_input = "Explain @focus".into();
        self.luna_ui.composer_cursor = self.luna_ui.chat_input.chars().count();
        self.luna_ui.mention_query = Some("focus".into());
        self.luna_ui.mention_selected = 0;
        self.focus_luna_pane();
        self.focus_stack
            .push(crate::focus_stack::UiLayer::LunaMention);
        cx.notify();
        true
    }

    /// Open Luna Skills tab with search focus active (QA scenario 39_luna_skills).
    fn qa_luna_skills(&mut self, cx: &mut Context<Self>) -> bool {
        self.open_file(PathBuf::from("crates/meow-ui/src/view.rs"), cx);
        self.luna_ui.luna_open = true;
        self.luna_ui.tab = LunaTab::Skills;
        self.luna_ui.skills_search = "rust".into();
        self.luna_ui.focused_luna_field = Some(crate::luna::state::LunaInputField::SkillsSearch);
        self.focus_stack
            .push(crate::focus_stack::UiLayer::LunaSkillsSearch);
        cx.notify();
        true
    }
}
