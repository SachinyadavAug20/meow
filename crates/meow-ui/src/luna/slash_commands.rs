//! Luna composer slash commands (`/clear`, `/compact`, `/fix`, `/review`,
//! `/test`) dispatched at the top of [`crate::luna::composer_input::send_luna_message`].

use crate::luna::composer_input::send_luna_message;
use crate::luna::git_diff::{git_diff, git_working_tree_diff};
use crate::view::EditorView;
use gpui::Context;
use meow_core::breadcrumbs;
use meow_core::luna::{ContextPill, ContextPillKind};
use meow_engine::luna::{load_custom_commands, render_custom_command};

/// Available commands, shown for unknown input.
const AVAILABLE: &str = "/clear · /compact · /diff · /explain · /fix · /review · /test";

/// Parse a slash command body into `(command, args)`.
///
/// `input` may include the leading `/` and surrounding whitespace; both are
/// stripped here. Command and args are split on any whitespace (not just `' '`)
/// so `/diff\targ` and `/review  src` parse correctly.
pub(crate) fn parse_command(input: &str) -> (&str, &str) {
    let trimmed = input.trim_start().trim_start_matches('/').trim_start();
    match trimmed.split_once(|c: char| c.is_whitespace()) {
        Some((cmd, args)) => (cmd, args.trim()),
        None => (trimmed, ""),
    }
}

/// Fold all but the last 4 messages into a single compacted summary message.
///
/// Returns the number of messages folded (0 when nothing was compacted).
pub(crate) fn compact_messages(messages: &mut Vec<meow_engine::luna::ChatMessage>) -> usize {
    if messages.len() <= 4 {
        return 0;
    }
    let folded = messages.len();
    let keep = messages.split_off(messages.len() - 4);
    messages.clear();
    messages.push(meow_engine::luna::ChatMessage::text(
        meow_engine::luna::Role::System,
        format!("[Compacted earlier conversation — {folded} turns]"),
    ));
    messages.extend(keep);
    folded
}

/// Dispatch a slash command. Returns `true` when `input` was a slash command
/// that was handled locally (and should NOT be forwarded to the LLM).
pub(crate) fn dispatch(view: &mut EditorView, cx: &mut Context<EditorView>, input: &str) -> bool {
    let (cmd, args) = parse_command(input);
    match cmd {
        "clear" => {
            view.luna.start_new_session();
            view.luna_ui.chat_input.clear();
            view.session
                .workspace
                .set_status("Started new Luna session".to_string());
            cx.notify();
            true
        }
        "compact" => {
            let folded = compact_messages(&mut view.luna.session.messages);
            if folded > 0 {
                view.luna.usage.total = 0;
                view.session
                    .workspace
                    .set_status("Compacted conversation history".to_string());
            }
            cx.notify();
            true
        }
        "fix" => {
            attach_fix_pills(view);
            let prompt = if args.is_empty() {
                "Fix the active diagnostics in this file.".to_string()
            } else {
                format!("Fix the active diagnostics in this file. {args}")
            };
            view.luna_ui.chat_input = prompt;
            send_luna_message(view, cx);
            true
        }
        "review" => {
            let diff = git_diff(view);
            let (redacted, _redacted_count) = meow_engine::luna::redact_secrets_tool(&diff);
            let prompt = if redacted.is_empty() {
                "Review the current workspace changes. There are no uncommitted changes."
                    .to_string()
            } else {
                format!("Review these workspace changes:\n\n```diff\n{redacted}\n```")
            };
            view.luna_ui.chat_input = prompt;
            send_luna_message(view, cx);
            true
        }
        "diff" => {
            let diff = git_working_tree_diff(view);
            if diff.trim().is_empty() {
                view.session
                    .workspace
                    .set_status("No working-tree git diff to review".to_string());
                cx.notify();
                return true;
            }
            let (redacted, _redacted_count) = meow_engine::luna::redact_secrets_tool(&diff);
            let prompt = format!(
                "Review the following working-tree git diff for bugs, edge cases, and \
                 architectural/LOC issues:\n\n```diff\n{redacted}\n```"
            );
            view.luna_ui.chat_input = prompt;
            send_luna_message(view, cx);
            true
        }
        "test" => {
            view.runner.open = true;
            view.runner.tab = crate::runner_state::BottomDrawerTab::Runner;
            view.session
                .workspace
                .set_status("Running tests…".to_string());
            crate::runner_commands::run_command(view, "cargo test --lib".to_string(), cx);
            true
        }
        "explain" => {
            attach_explain_pill(view);
            let prompt = if args.is_empty() {
                "Explain the selected code or enclosing symbol in concise technical terms."
                    .to_string()
            } else {
                format!("Explain the selected code or enclosing symbol. {args}")
            };
            view.luna_ui.chat_input = prompt;
            send_luna_message(view, cx);
            true
        }
        _ => {
            // Look up user-defined custom commands from .meow/commands/*.md.
            let root = view.session.workspace.root_dir.clone().unwrap_or_default();
            let custom = load_custom_commands(&root);
            if let Some(cmd) = custom.iter().find(|c| c.name == cmd) {
                let active_file = view
                    .session
                    .workspace
                    .active_buffer()
                    .and_then(|b| b.path.as_ref())
                    .and_then(|p| p.strip_prefix(&root).ok())
                    .and_then(|p| p.to_str())
                    .map(|s| s.to_string());
                let rendered = render_custom_command(cmd, args, active_file.as_deref());
                view.luna_ui.chat_input = rendered;
                send_luna_message(view, cx);
                return true;
            }
            let custom_names: Vec<&str> = custom.iter().map(|c| c.name.as_str()).collect();
            if !custom_names.is_empty() {
                view.session.workspace.set_status(format!(
                    "Unknown slash command. Built-ins: {AVAILABLE} · Custom: {}",
                    custom_names.join(" · ")
                ));
            } else {
                view.session
                    .workspace
                    .set_status(format!("Unknown slash command. Available: {AVAILABLE}"));
            }
            cx.notify();
            true
        }
    }
}

/// Attach `Sel` (±15 lines around cursor) and `Diag` (active-buffer diagnostics)
/// context pills for `/fix`.
fn attach_fix_pills(view: &mut EditorView) {
    let active_path = view
        .session
        .workspace
        .active_buffer()
        .and_then(|b| b.path.clone());
    view.luna_ui.context.push(ContextPill {
        path: String::new(),
        line_range: None,
        kind: ContextPillKind::Sel,
        pinned: false,
    });
    if let Some(path) = active_path {
        view.luna_ui.context.push(ContextPill {
            path: path.to_string_lossy().to_string(),
            line_range: None,
            kind: ContextPillKind::Diag,
            pinned: false,
        });
    }
}

/// Attach the current selection (as a `Sel` pill) or, failing that, the
/// enclosing symbol at the cursor (as a `Sym` pill) for `/explain`.
fn attach_explain_pill(view: &mut EditorView) {
    let sel = view.session.selection;
    if !sel.is_empty() {
        // Non-empty selection: attach the whole active buffer as a Sel pill
        // (resolved at send time to the buffer's selection window).
        view.luna_ui.context.push(ContextPill {
            path: String::new(),
            line_range: None,
            kind: ContextPillKind::Sel,
            pinned: false,
        });
        return;
    }
    // No selection: attach the enclosing symbol at the cursor.
    let Some(buf) = view.session.workspace.active_buffer() else {
        return;
    };
    let cursor_line = buf.cursor_position().line;
    let text: String = (0..buf.line_count())
        .filter_map(|l| buf.line_str(l))
        .collect::<Vec<_>>()
        .join("\n");
    if let Some(sym) = breadcrumbs::find_enclosing_symbol(&text, buf.language, cursor_line) {
        view.luna_ui.context.push(ContextPill {
            path: sym.name,
            line_range: Some((sym.start_line, sym.end_line)),
            kind: ContextPillKind::Sym,
            pinned: false,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_command_splits_cmd_and_args() {
        assert_eq!(parse_command("clear"), ("clear", ""));
        assert_eq!(parse_command("compact"), ("compact", ""));
        assert_eq!(parse_command("fix"), ("fix", ""));
        assert_eq!(parse_command("fix the bug"), ("fix", "the bug"));
        assert_eq!(parse_command("review"), ("review", ""));
        assert_eq!(parse_command("test"), ("test", ""));
        assert_eq!(parse_command("   "), ("", ""));
    }

    #[test]
    fn parse_command_strips_leading_slash_and_whitespace() {
        assert_eq!(parse_command("/clear"), ("clear", ""));
        assert_eq!(parse_command("/ clear"), ("clear", ""));
        assert_eq!(parse_command("/diff\targ"), ("diff", "arg"));
        assert_eq!(parse_command("/review  src"), ("review", "src"));
        assert_eq!(parse_command("  /compact  "), ("compact", ""));
    }

    #[test]
    fn parse_command_tab_and_multiple_spaces() {
        assert_eq!(parse_command("/fix\tfile.rs"), ("fix", "file.rs"));
        assert_eq!(
            parse_command("/explain   this function"),
            ("explain", "this function")
        );
    }

    #[test]
    fn compact_messages_folds_older_messages() {
        let mut messages: Vec<meow_engine::luna::ChatMessage> = (0..6)
            .map(|i| {
                meow_engine::luna::ChatMessage::text(
                    meow_engine::luna::Role::User,
                    format!("message {i}"),
                )
            })
            .collect();
        let folded = compact_messages(&mut messages);
        assert_eq!(folded, 6);
        // Last 4 kept verbatim, plus 1 compacted summary = 5 total.
        assert_eq!(messages.len(), 5);
        assert!(
            messages
                .iter()
                .any(|m| m.text_concat().contains("[Compacted earlier conversation"))
        );
        // The last 4 (messages 2..5) preserved verbatim.
        assert_eq!(messages[1].text_concat(), "message 2");
        assert_eq!(messages[4].text_concat(), "message 5");
    }

    #[test]
    fn compact_messages_no_fold_when_few_messages() {
        let mut messages: Vec<meow_engine::luna::ChatMessage> =
            vec![meow_engine::luna::ChatMessage::text(
                meow_engine::luna::Role::User,
                "hi",
            )];
        assert_eq!(compact_messages(&mut messages), 0);
        assert_eq!(messages.len(), 1);
    }

    #[test]
    fn compact_messages_empty() {
        let mut messages: Vec<meow_engine::luna::ChatMessage> = Vec::new();
        assert_eq!(compact_messages(&mut messages), 0);
    }
}
