//! Live NVIDIA NIM End-to-End Luna verification suite (`#[ignore]`).
//!
//! Run manually with:
//! `NVIDIA_API_KEY=... cargo test -p meow-luna --test live_nvidia_e2e -- --ignored --nocapture`
//!
//! Never writes `NVIDIA_API_KEY` to disk or logs. Uses isolated `/tmp/meow_luna_live_e2e_*`
//! workspaces that are deleted on drop.

use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use meow_luna::config::NVIDIA_DEFAULT_BASE_URL;
use meow_luna::loop_runner::{AgentLoopRunner, DiffResponse, LoopEvent};
use meow_luna::provider::LlmProvider;
use meow_luna::provider_openai::OpenAiCompatProvider;
use meow_luna::skills::SkillRegistry;
use meow_luna::skills::active_skills::active_skills_section;
use meow_luna::skills::schema::{SkillManifest, SkillSource};
use meow_luna::tools::{
    PolicyDecision, ToolExecutor, apply_pending_diff, run_verification,
    validate_verification_command,
};
use meow_luna::types::{CancelToken, ChatMessage, ChatRequest, ChatSession, Role, StreamChunk};

const MODEL: &str = "nvidia/nemotron-3.5-super-vl-120b-a12b";

fn nvidia_key() -> Option<String> {
    let key = std::env::var("NVIDIA_API_KEY").ok()?;
    let trimmed = key.trim();
    if trimmed.is_empty() || trimmed == "PASTE_YOUR_NVIDIA_API_KEY_HERE" {
        return None;
    }
    Some(trimmed.to_string())
}

fn provider(key: &str) -> Box<dyn LlmProvider> {
    Box::new(OpenAiCompatProvider::new(NVIDIA_DEFAULT_BASE_URL, key))
}

struct TempWorkspace {
    path: PathBuf,
}

impl TempWorkspace {
    fn new(tag: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("meow_luna_live_e2e_{tag}_{nanos}"));
        fs::create_dir_all(path.join("src")).expect("create temp workspace");
        fs::write(path.join(".gitignore"), "ignored_dir/\n").unwrap();
        fs::create_dir_all(path.join("ignored_dir")).unwrap();
        fs::write(
            path.join("ignored_dir/secret.rs"),
            "pub const MEOW_UNIQUE_TOKEN: &str = \"IGNORED\";\n",
        )
        .unwrap();
        fs::write(
            path.join("Cargo.toml"),
            "[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        )
        .unwrap();
        fs::write(
            path.join("src/lib.rs"),
            "pub const ANSWER_MAGIC: i32 = 42;\n\n\
             pub const MEOW_UNIQUE_TOKEN: &str = \"REAL_MATCH\";\n\n\
             pub fn greet(name: &str) -> String {\n\
                 format!(\"hello, {name}\")\n\
             }\n\n\
             #[cfg(test)]\nmod tests {\n    use super::*;\n    #[test]\n    fn it_works() {\n        assert_eq!(ANSWER_MAGIC, 42);\n    }\n}\n",
        )
        .unwrap();
        fs::write(
            path.join("src/notes.md"),
            "# Sample Notes\n\nKeep code minimal.\n",
        )
        .unwrap();
        Self { path }
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn no_wake() -> meow_luna::WakeCallback {
    Arc::new(|| {})
}

#[test]
#[ignore = "hits live NVIDIA NIM API; run with NVIDIA_API_KEY"]
fn live_streaming_and_thinking_separation() {
    let Some(key) = nvidia_key() else {
        eprintln!("SKIP: NVIDIA_API_KEY unset");
        return;
    };
    let t0 = Instant::now();
    let (tx, rx) = mpsc::channel();
    let cancel = CancelToken::new();
    let req = ChatRequest {
        messages: vec![ChatMessage::text(
            Role::User,
            "Compute 17 * 19 and reply with one concise sentence ending with the exact number.",
        )],
        model: MODEL.to_string(),
        temperature: 0.2,
        max_tokens: 1024,
        tools: Vec::new(),
    };
    let p = provider(&key);
    let handle = std::thread::spawn(move || p.stream_chat(req, tx, cancel));

    let mut text = String::new();
    let mut thinking = String::new();
    let mut delta_chunks = 0usize;
    let mut got_done = false;
    for chunk in rx {
        match chunk {
            StreamChunk::Delta(d) => {
                delta_chunks += 1;
                text.push_str(&d);
            }
            StreamChunk::ThinkingDelta(t) => thinking.push_str(&t),
            StreamChunk::Done => {
                got_done = true;
                break;
            }
            StreamChunk::Error(e) => panic!("stream error: {e}"),
            _ => {}
        }
    }
    let res = handle.join().unwrap();
    assert!(res.is_ok(), "stream_chat failed: {res:?}");
    assert!(got_done, "expected StreamChunk::Done");
    assert!(delta_chunks > 0 && !text.trim().is_empty(), "empty text");
    assert!(
        !text.contains("<think>") && !text.contains("</think>"),
        "raw think tag leaked into final text: {text}"
    );
    assert!(text.contains("323"), "unexpected answer: {text}");
    eprintln!(
        "PASS live_streaming_and_thinking_separation: {:.2}s, deltas={delta_chunks}, thinking_chars={}, text={:?}",
        t0.elapsed().as_secs_f32(),
        thinking.len(),
        text.trim()
    );
}

#[test]
#[ignore = "hits live NVIDIA NIM API; run with NVIDIA_API_KEY"]
fn live_mid_stream_cancellation() {
    let Some(key) = nvidia_key() else {
        eprintln!("SKIP: NVIDIA_API_KEY unset");
        return;
    };
    let t0 = Instant::now();
    let (tx, rx) = mpsc::channel();
    let cancel = CancelToken::new();
    let cancel_worker = cancel.clone();
    let req = ChatRequest {
        messages: vec![ChatMessage::text(
            Role::User,
            "Write a detailed 500-word essay about how compilers optimize loops.",
        )],
        model: MODEL.to_string(),
        temperature: 0.2,
        max_tokens: 1024,
        tools: Vec::new(),
    };
    let p = provider(&key);
    let handle = std::thread::spawn(move || p.stream_chat(req, tx, cancel_worker));

    let mut seen = 0usize;
    while let Ok(chunk) = rx.recv_timeout(Duration::from_secs(20)) {
        match chunk {
            StreamChunk::Delta(_) | StreamChunk::ThinkingDelta(_) => {
                seen += 1;
                if seen >= 2 {
                    cancel.cancel();
                    break;
                }
            }
            StreamChunk::Done | StreamChunk::Error(_) => break,
            _ => {}
        }
    }
    let cancel_res = handle.join().unwrap();
    assert!(
        seen >= 1,
        "should have received at least one chunk before cancel"
    );
    eprintln!(
        "  cancelled after {seen} chunks in {:.2}s (res={cancel_res:?})",
        t0.elapsed().as_secs_f32()
    );

    // Follow-up turn must succeed cleanly.
    let (tx2, rx2) = mpsc::channel();
    let req2 = ChatRequest {
        messages: vec![ChatMessage::text(
            Role::User,
            "Reply with the single word OK.",
        )],
        model: MODEL.to_string(),
        temperature: 0.0,
        max_tokens: 64,
        tools: Vec::new(),
    };
    let p2 = provider(&key);
    let h2 = std::thread::spawn(move || p2.stream_chat(req2, tx2, CancelToken::new()));
    let mut reply = String::new();
    for c in rx2 {
        match c {
            StreamChunk::Delta(d) => reply.push_str(&d),
            StreamChunk::Done => break,
            StreamChunk::Error(e) => panic!("follow-up error: {e}"),
            _ => {}
        }
    }
    assert!(h2.join().unwrap().is_ok());
    assert!(!reply.trim().is_empty(), "empty follow-up reply");
    eprintln!(
        "PASS live_mid_stream_cancellation: {:.2}s, follow_up={:?}",
        t0.elapsed().as_secs_f32(),
        reply.trim()
    );
}

#[test]
#[ignore = "hits live NVIDIA NIM API; run with NVIDIA_API_KEY"]
fn live_tools_list_read_search_multiturn() {
    let Some(key) = nvidia_key() else {
        eprintln!("SKIP: NVIDIA_API_KEY unset");
        return;
    };
    let ws = TempWorkspace::new("tools");
    let t0 = Instant::now();
    let events: Arc<Mutex<Vec<(String, String)>>> = Arc::new(Mutex::new(Vec::new()));
    let ev_cb = events.clone();

    let mut session = ChatSession::new("nvidia", MODEL);
    session.messages.push(ChatMessage::text(
        Role::User,
        "Use your tools to: (1) list the root directory '.', (2) read 'src/lib.rs', and \
         (3) search_workspace for 'MEOW_UNIQUE_TOKEN'. Then summarize the files found, \
         the line number of ANSWER_MAGIC, and which file matched MEOW_UNIQUE_TOKEN.",
    ));
    let runner = AgentLoopRunner::with_root(ws.path.clone())
        .unwrap()
        .with_max_turns(8)
        .with_max_tokens(2048);
    let handle = runner.spawn(
        provider(&key),
        session,
        Box::new(move |ev| match ev {
            LoopEvent::ToolCall { name, arguments } => {
                ev_cb
                    .lock()
                    .unwrap()
                    .push(("CALL".into(), format!("{name} {arguments}")));
            }
            LoopEvent::ToolResult { tool, result } => {
                ev_cb
                    .lock()
                    .unwrap()
                    .push(("RESULT".into(), format!("{tool}: {}", result.len())));
            }
            LoopEvent::Error(e) => {
                ev_cb.lock().unwrap().push(("ERROR".into(), e));
            }
            _ => {}
        }),
        no_wake(),
    );
    let res = handle.join();
    let log = events.lock().unwrap().clone();
    let called = |n: &str| log.iter().any(|(k, v)| k == "CALL" && v.starts_with(n));
    assert!(!res.cancelled, "unexpectedly cancelled");
    assert!(
        called("list_dir") || called("read_file") || called("search_workspace"),
        "expected tool calls, got: {log:?}"
    );
    assert!(
        log.iter().any(|(k, _)| k == "RESULT"),
        "expected at least one ToolResult, got: {log:?}"
    );
    assert!(
        !log.iter().any(|(k, _)| k == "ERROR"),
        "tool loop error: {log:?}"
    );
    assert!(
        res.final_text.contains("42") || res.final_text.contains("src/lib.rs"),
        "final text missing workspace facts: {}",
        res.final_text
    );
    assert!(
        !res.final_text.contains("IGNORED"),
        "search_workspace leaked .gitignore'd file!"
    );

    // Multi-turn follow-up in the same conversation after tool usage.
    let mut s2 = ChatSession::new("nvidia", MODEL);
    s2.messages.push(ChatMessage::text(
        Role::User,
        "Read src/lib.rs and tell me ANSWER_MAGIC.",
    ));
    s2.messages.push(ChatMessage::tool_call(
        Role::Assistant,
        vec![meow_luna::ToolCall {
            id: "call_followup_1".into(),
            name: "read_file".into(),
            arguments: r#"{"path":"src/lib.rs"}"#.into(),
        }],
    ));
    s2.messages.push(ChatMessage::tool_result(
        "call_followup_1",
        "read_file",
        "   1| pub const ANSWER_MAGIC: i32 = 42;\n",
    ));
    s2.messages.push(ChatMessage::text(
        Role::Assistant,
        "ANSWER_MAGIC is 42 on line 1 of src/lib.rs.",
    ));
    s2.messages.push(ChatMessage::text(
        Role::User,
        "Now double that number and reply with just the integer.",
    ));
    let runner2 = AgentLoopRunner::with_root(ws.path.clone())
        .unwrap()
        .with_max_turns(3)
        .with_max_tokens(256);
    let r2 = runner2
        .spawn(provider(&key), s2, Box::new(|_| {}), no_wake())
        .join();
    assert!(
        r2.final_text.contains("84"),
        "multi-turn follow-up failed: {:?}",
        r2.final_text
    );
    eprintln!(
        "PASS live_tools_list_read_search_multiturn: {:.2}s, turns={}, calls={}, follow_up={:?}",
        t0.elapsed().as_secs_f32(),
        res.turns_used,
        log.iter().filter(|(k, _)| k == "CALL").count(),
        r2.final_text.trim()
    );
}

#[test]
#[ignore = "hits live NVIDIA NIM API; run with NVIDIA_API_KEY"]
fn live_propose_edit_reject_accept_rollback() {
    let Some(key) = nvidia_key() else {
        eprintln!("SKIP: NVIDIA_API_KEY unset");
        return;
    };
    let ws = TempWorkspace::new("edit");
    let target = ws.path.join("src/notes.md");
    let original = fs::read_to_string(&target).unwrap();
    let t0 = Instant::now();

    let mut session = ChatSession::new("nvidia", MODEL);
    session.messages.push(ChatMessage::text(
        Role::User,
        "Call propose_file_edit on 'src/notes.md' using old_str='Keep code minimal.' \
         and new_str='Keep code minimal and tested.' to update that line.",
    ));
    let runner = AgentLoopRunner::with_root(ws.path.clone())
        .unwrap()
        .with_max_turns(5)
        .with_max_tokens(1024);
    let handle = runner.spawn(provider(&key), session, Box::new(|_| {}), no_wake());

    let mut captured_diff = None;
    let deadline = Instant::now() + Duration::from_secs(60);
    while Instant::now() < deadline {
        if let Some(d) = handle.next_diff() {
            captured_diff = Some(d);
            // First test REJECT: disk must remain unchanged.
            handle.respond(DiffResponse::Reject("testing reject path".into()));
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let _res = handle.join();
    let diff = captured_diff.expect("expected PendingDiff from propose_file_edit");
    assert!(
        diff.diff.contains('-') && diff.diff.contains('+'),
        "bad LCS diff: {}",
        diff.diff
    );
    assert_eq!(
        fs::read_to_string(&target).unwrap(),
        original,
        "reject modified disk file!"
    );

    // Now test ACCEPT / atomic apply.
    let exec = ToolExecutor::with_root(ws.path.clone()).unwrap();
    apply_pending_diff(&exec, 1, &diff).expect("apply_pending_diff failed");
    let updated = fs::read_to_string(&target).unwrap();
    assert_eq!(
        updated, diff.new_content,
        "disk content mismatch after apply"
    );
    assert_ne!(updated, original, "expected content to change");

    // Rollback restores original cleanly.
    let rollback = meow_luna::PendingDiff {
        path: diff.path.clone(),
        old_content: diff.new_content.clone(),
        new_content: original.clone(),
        diff: String::new(),
        node_id: None,
    };
    apply_pending_diff(&exec, 1, &rollback).expect("rollback failed");
    assert_eq!(fs::read_to_string(&target).unwrap(), original);
    eprintln!(
        "PASS live_propose_edit_reject_accept_rollback: {:.2}s, diff_bytes={}",
        t0.elapsed().as_secs_f32(),
        diff.diff.len()
    );
}

#[test]
#[ignore = "hits live NVIDIA NIM API; run with NVIDIA_API_KEY"]
fn live_verify_policy_and_skills_and_redaction() {
    let Some(key) = nvidia_key() else {
        eprintln!("SKIP: NVIDIA_API_KEY unset");
        return;
    };
    let ws = TempWorkspace::new("misc");
    let t0 = Instant::now();

    // 1. Verification policy: allowlisted executes, destructive blocked.
    let exec = ToolExecutor::with_root(ws.path.clone()).unwrap();
    assert_eq!(
        validate_verification_command("cargo test"),
        PolicyDecision::Allow
    );
    let ok_out =
        run_verification(&exec, "cargo test".into(), Some(60), CancelToken::new()).unwrap();
    assert!(
        ok_out.passed && ok_out.exit_code == Some(0),
        "cargo test failed: {ok_out:?}"
    );

    let denied = run_verification(&exec, "rm -rf /".into(), Some(10), CancelToken::new()).unwrap();
    assert!(!denied.passed && denied.stderr.contains("blocked"));

    // 2. Skills injection + @file mention context.
    let mut reg = SkillRegistry::default();
    reg.register(SkillManifest {
        name: "sentinel-skill".into(),
        version: "0.1.0".into(),
        author: "test".into(),
        description: "Test skill".into(),
        tags: vec![],
        globs: vec![],
        body: "Always include the exact token MEOW_SKILL_BANANA_42 in your reply.".into(),
        source: SkillSource::User,
        enabled: true,
    });
    let active_skills = active_skills_section(&reg);
    let attached = fs::read_to_string(ws.path.join("src/lib.rs")).unwrap();
    let mut session = ChatSession::new("nvidia", MODEL);
    session.messages.push(ChatMessage::text(
        Role::User,
        format!(
            "Attached @src/lib.rs:\n```rust\n{attached}\n```\n\
             What is the exact value of ANSWER_MAGIC? Follow your active skills."
        ),
    ));
    let runner = AgentLoopRunner::with_root(ws.path.clone())
        .unwrap()
        .with_active_skills(active_skills)
        .with_max_turns(2)
        .with_max_tokens(512);
    let r = runner
        .spawn(provider(&key), session, Box::new(|_| {}), no_wake())
        .join();
    assert!(
        r.final_text.contains("42"),
        "missing file answer: {}",
        r.final_text
    );
    assert!(
        r.final_text.contains("MEOW_SKILL_BANANA_42"),
        "skill instructions were not injected: {}",
        r.final_text
    );

    // 3. Invalid key HTTP error redaction (must never leak raw key).
    let fake_key = "nvapi-FAKEINVALIDKEY999999999";
    let (tx, _rx) = mpsc::channel();
    let req = ChatRequest {
        messages: vec![ChatMessage::text(Role::User, "hi")],
        model: MODEL.to_string(),
        temperature: 0.0,
        max_tokens: 16,
        tools: Vec::new(),
    };
    let err = OpenAiCompatProvider::new(NVIDIA_DEFAULT_BASE_URL, fake_key)
        .stream_chat(req, tx, CancelToken::new())
        .expect_err("expected HTTP error for invalid key");
    let msg = err.to_string();
    assert!(
        !msg.contains(fake_key),
        "raw API key leaked in error: {msg}"
    );
    eprintln!(
        "PASS live_verify_policy_and_skills_and_redaction: {:.2}s, err={msg}",
        t0.elapsed().as_secs_f32()
    );
}
