//! Integration tests for `meow-luna`: SSE frame parsing, config loading, and
//! cancellation — no live network access required.

use meow_luna::LunaEvent;
use meow_luna::config::{LunaConfig, NVIDIA_DEFAULT_BASE_URL, ProviderDefaults, ProviderKind};
use meow_luna::provider::LlmProvider;
use meow_luna::runtime::LunaRuntime;
use meow_luna::sse::{SseParser, is_done};
use meow_luna::types::{CancelToken, ChatMessage, ChatRequest, Role, StreamChunk};
use std::io::Cursor;
use std::sync::mpsc::Sender;

fn parse(input: &str) -> Vec<meow_luna::sse::SseEvent> {
    let mut parser = SseParser::new(Cursor::new(input));
    let mut out = Vec::new();
    while let Some(e) = parser.next_event().unwrap() {
        out.push(e);
    }
    out
}

// A stub provider that records chunks and respects cancellation, so we can test
// the runtime end-to-end without the network.
struct StubProvider {
    chunks: Vec<StreamChunk>,
    cancel_after: Option<usize>,
}

impl LlmProvider for StubProvider {
    fn name(&self) -> &'static str {
        "stub"
    }

    fn stream_chat(
        &self,
        _req: ChatRequest,
        tx: Sender<StreamChunk>,
        cancel: CancelToken,
    ) -> Result<(), meow_luna::error::LunaError> {
        for (i, chunk) in self.chunks.iter().enumerate() {
            if cancel.is_cancelled() {
                return Err(meow_luna::error::LunaError::Cancelled);
            }
            if let Some(n) = self.cancel_after
                && i >= n
            {
                return Err(meow_luna::error::LunaError::Cancelled);
            }
            let _ = tx.send(chunk.clone());
        }
        Ok(())
    }
}

#[test]
fn openai_sse_frames_parse_to_deltas() {
    let input = "data: {\"choices\":[{\"delta\":{\"content\":\"Hello\"}}]}\n\n\
                 data: {\"choices\":[{\"delta\":{\"content\":\" world\"}}]}\n\n\
                 data: [DONE]\n\n";
    let events = parse(input);
    assert_eq!(events.len(), 3);
    assert!(is_done(&events[2].data));
    assert!(events[0].data.contains("\"content\":\"Hello\""));
}

#[test]
fn anthropic_sse_frames_parse_to_content_block_delta() {
    let input = "event: message_delta\n\
                 data: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"hi\"}}\n\n\
                 data: [DONE]\n\n";
    let events = parse(input);
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].event.as_deref(), Some("message_delta"));
    assert!(events[0].data.contains("content_block_delta"));
    assert!(is_done(&events[1].data));
}

#[test]
fn gemini_sse_frames_parse_to_candidate_text() {
    let input = "data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"A\"}]}]}}\n\n\
                 data: {\"candidates\":[{\"content\":{\"parts\":[{\"text\":\"B\"}]}]}}\n\n";
    let events = parse(input);
    assert_eq!(events.len(), 2);
    assert!(events[0].data.contains("\"text\":\"A\""));
    assert!(events[1].data.contains("\"text\":\"B\""));
}

#[test]
fn config_defaults_and_kind_env_vars() {
    let cfg = LunaConfig::default();
    assert_eq!(cfg.active.as_deref(), None);
    assert!(cfg.profiles.contains_key("default"));

    assert_eq!(ProviderKind::OpenAiCompat.env_var(), "OPENAI_API_KEY");
    assert_eq!(ProviderKind::Anthropic.env_var(), "ANTHROPIC_API_KEY");
    assert_eq!(ProviderKind::Gemini.env_var(), "GEMINI_API_KEY");
    assert_eq!(ProviderKind::Ollama.env_var(), "OLLAMA_API_KEY");
}

#[test]
fn config_api_key_masking_does_not_leak_raw_key() {
    unsafe {
        std::env::set_var("OPENAI_API_KEY", "sk-1234567890abcdef");
    }
    let cfg = LunaConfig::default();
    let masked = cfg.api_key_masked().expect("key present");
    assert!(masked.starts_with("sk-"));
    assert!(masked.ends_with("cdef"));
    assert!(!masked.contains("1234567890"));
    unsafe {
        std::env::remove_var("OPENAI_API_KEY");
    }
}

#[test]
fn runtime_streams_deltas_and_done() {
    let mut rt = LunaRuntime::new();
    let events = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let events_c = events.clone();
    let on_event = move |e: LunaEvent| {
        events_c.lock().unwrap().push(e);
    };
    let wake = std::sync::Arc::new(|| {});

    let _id = rt.start(
        Box::new(StubProvider {
            chunks: vec![
                StreamChunk::Delta("ab".into()),
                StreamChunk::Delta("cd".into()),
                StreamChunk::Done,
            ],
            cancel_after: None,
        }),
        ChatRequest {
            messages: vec![ChatMessage::text(Role::User, "hi")],
            model: "m".into(),
            temperature: 0.2,
            max_tokens: 100,
            tools: Vec::new(),
        },
        Box::new(on_event),
        wake,
    );
    std::thread::sleep(std::time::Duration::from_millis(50));
    rt.reap();

    let evs = events.lock().unwrap();
    let deltas: Vec<String> = evs
        .iter()
        .filter_map(|e| match e {
            LunaEvent::Delta { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(deltas, vec!["ab", "cd"]);
    assert!(evs.iter().any(|e| matches!(e, LunaEvent::Done { .. })));
}

#[test]
fn runtime_cancel_stops_stream() {
    let mut rt = LunaRuntime::new();
    let events = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let events_c = events.clone();
    let on_event = move |e: LunaEvent| {
        events_c.lock().unwrap().push(e);
    };
    let wake = std::sync::Arc::new(|| {});

    let id = rt.start(
        Box::new(StubProvider {
            chunks: vec![
                StreamChunk::Delta("a".into()),
                StreamChunk::Delta("b".into()),
                StreamChunk::Delta("c".into()),
            ],
            cancel_after: Some(1),
        }),
        ChatRequest {
            messages: vec![ChatMessage::text(Role::User, "hi")],
            model: "m".into(),
            temperature: 0.2,
            max_tokens: 100,
            tools: Vec::new(),
        },
        Box::new(on_event),
        wake,
    );
    rt.cancel(id);
    std::thread::sleep(std::time::Duration::from_millis(50));
    rt.reap();

    let evs = events.lock().unwrap();
    let count = evs
        .iter()
        .filter(|e| matches!(e, LunaEvent::Delta { .. }))
        .count();
    assert!(count < 3, "cancel should truncate the stream, got {count}");
}

#[test]
fn cancel_token_defaults_to_false() {
    let c = CancelToken::new();
    assert!(!c.is_cancelled());
    c.cancel();
    assert!(c.is_cancelled());
}

#[test]
fn nvidia_provider_defaults() {
    assert_eq!(ProviderKind::Nvidia.label(), "NVIDIA NIM");
    assert_eq!(ProviderKind::Nvidia.env_var(), "NVIDIA_API_KEY");
    assert_eq!(
        ProviderKind::Nvidia.default_model(),
        "nvidia/nemotron-3.5-super-vl-120b-a12b"
    );
    assert_eq!(ProviderDefaults::temperature(ProviderKind::Nvidia), 0.2);
    assert_eq!(ProviderDefaults::max_tokens(ProviderKind::Nvidia), 8192);
    assert_eq!(
        ProviderDefaults::base_url(ProviderKind::Nvidia),
        Some(NVIDIA_DEFAULT_BASE_URL)
    );
}

#[test]
fn nvidia_api_key_masking_does_not_leak_raw_key() {
    unsafe {
        std::env::set_var("NVIDIA_API_KEY", "nvapi-1234567890abcdef");
    }
    let cfg = LunaConfig {
        active: Some("nvidia".to_string()),
        ..Default::default()
    };
    let masked = cfg.api_key_masked().expect("nvidia key present");
    assert!(masked.starts_with("nvap"));
    assert!(masked.ends_with("cdef"));
    assert!(!masked.contains("1234567890"));
    unsafe {
        std::env::remove_var("NVIDIA_API_KEY");
    }
}

#[test]
fn luna_config_default_has_nvidia_profile() {
    let cfg = LunaConfig::default();
    assert!(cfg.profiles.contains_key("nvidia"));
    let p = cfg.profiles.get("nvidia").unwrap();
    assert_eq!(p.kind, ProviderKind::Nvidia);
    assert_eq!(p.model, "nvidia/nemotron-3.5-super-vl-120b-a12b");
    assert_eq!(p.base_url(), NVIDIA_DEFAULT_BASE_URL);
}
