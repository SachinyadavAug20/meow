//! Unit tests for Luna slash command parsing and history compaction.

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
