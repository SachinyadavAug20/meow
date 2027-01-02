//! Provider resolution and turn routing for [`LunaEngine`](crate::luna::engine::LunaEngine).
//!
//! Resolves the configured LLM provider (honoring the test-only override) and
//! routes `Controlled` turns to the live [`AgentLoopRunner`] and `DirectChat`
//! turns to the single-turn runtime.

use crate::luna::engine::{LunaEngine, LunaMode};
use meow_luna::event::WakeCallback;
use meow_luna::provider::{AnthropicProvider, GeminiProvider, LlmProvider, OpenAiCompatProvider};
use meow_luna::types::{ChatMessage, ContentPart, Role};
use meow_luna::{GateError, Policy, SecurityGate, effective_local_only};
use std::path::Path;
use std::time::Instant;

/// Begin a turn: push the user message + an assistant placeholder, resolve the
/// provider (honoring the test-only override), then route to Controlled (live
/// loop) or DirectChat (single-turn). `start_stream` delegates here.
pub fn start_turn(engine: &mut LunaEngine, mut user_msg: ChatMessage, wake: WakeCallback) {
    // Stop any in-flight stream first so a new turn cleanly cancels it.
    engine.stop_stream();
    engine.error = None;
    engine.streaming = true;
    engine.tool_traces.clear();
    engine.pending_diff = None;
    engine.modified_files.clear();
    engine.loop_handle = None;
    engine.loop_cancel = None;
    engine.request_id = None;

    let policy = Policy::load();

    // Enterprise policy guardrail: disable outbound AI entirely when the
    // corporate policy file disables it. Checked before any provider
    // resolution so a policy-off turn never reaches the network.
    if policy.disable_ai {
        engine.error = Some(
            "Outbound AI is disabled by corporate policy (policy.toml). \
             Contact your IT administrator to re-enable."
                .to_string(),
        );
        engine.streaming = false;
        return;
    }

    let profile = match engine.config.profile().cloned() {
        Some(p) => p,
        None => {
            engine.error = Some("no provider profile configured".to_string());
            engine.streaming = false;
            return;
        }
    };

    engine.session.provider = profile.kind.label().to_string();
    engine.session.model = profile.model.clone();

    // Enterprise security gate: provider allowlist, Local-Only loopback
    // validation, and secret redaction funneled through a single ordered
    // pipeline so no AI turn can bypass DLP.
    let provider_label = profile.kind.label().to_string();
    let base_url = profile.base_url().to_string();
    let local_only = effective_local_only(&policy, engine.config.is_local_only());
    // The chat turn has no single file-path context, so ContextShield is not
    // applied here (it guards file attachments in the branch-review path).
    let root = Path::new("");

    let outbound_text: String = user_msg
        .parts
        .iter()
        .filter_map(|part| match part {
            ContentPart::Text(text) => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n");

    match SecurityGate::prepare_outbound(
        &policy,
        local_only,
        &provider_label,
        &base_url,
        root,
        None,
        &outbound_text,
    ) {
        Ok(verdict) => {
            // Apply the sanitized text back to the message parts.
            let mut remaining = verdict.sanitized_text.split('\n');
            for part in &mut user_msg.parts {
                if let ContentPart::Text(text) = part {
                    *text = remaining.next().unwrap_or("").to_string();
                }
            }
            engine.secrets_redacted = verdict.redacted_count;
        }
        Err(err) => {
            engine.error = Some(match err {
                GateError::ProviderBlocked { provider } => {
                    let allowed = policy
                        .allowed_providers
                        .as_deref()
                        .unwrap_or(&[])
                        .join(", ");
                    format!(
                        "Provider '{provider}' is blocked by corporate policy (policy.toml). \
                         Allowed providers: {allowed}"
                    )
                }
                GateError::NotLocalOnly { url } => url,
                GateError::AiDisabled => {
                    "Outbound AI is disabled by corporate policy (policy.toml). \
                     Contact your IT administrator to re-enable."
                        .to_string()
                }
                GateError::ContextShielded { name } => {
                    format!("Blocked by corporate context policy: '{name}'")
                }
            });
            engine.streaming = false;
            return;
        }
    }

    engine.turn_start = Some(Instant::now());

    let profile = match engine.config.profile().cloned() {
        Some(p) => p,
        None => {
            engine.error = Some("no provider profile configured".to_string());
            engine.streaming = false;
            return;
        }
    };

    engine.session.provider = profile.kind.label().to_string();
    engine.session.model = profile.model.clone();

    // Enterprise policy: restrict the set of allowed providers. Block any
    // provider not on the allowlist with a clear policy message before any
    // provider construction or network call.
    if !policy.provider_allowed(profile.kind.label()) {
        let allowed = policy
            .allowed_providers
            .as_deref()
            .unwrap_or(&[])
            .join(", ");
        engine.error = Some(format!(
            "Provider '{}' is blocked by corporate policy (policy.toml). \
             Allowed providers: {allowed}",
            profile.kind.label()
        ));
        engine.streaming = false;
        return;
    }

    // Enterprise policy: `force_local_only` overrides the user's Local-Only
    // toggle (policy wins) and refuses any remote base URL before any network
    // call is attempted. Only loopback hosts (localhost, 127.0.0.1, ::1)
    // are allowed.
    if effective_local_only(&policy, engine.config.is_local_only())
        && let Err(msg) = meow_luna::url_validation::validate_loopback_url(profile.base_url())
    {
        engine.error = Some(msg);
        engine.streaming = false;
        return;
    }

    // Validate the API key and construct the provider BEFORE pushing the user
    // message and assistant placeholder, so a config error never leaves
    // Validate the API key and construct the provider BEFORE pushing the user
    // message and assistant placeholder, so a config error never leaves
    // orphaned messages in the session. A test provider (if set) takes
    // precedence and is used without requiring an API key.
    let provider: Box<dyn LlmProvider> = match engine.test_provider.take() {
        Some(p) => p,
        None => {
            let key = match profile.api_key() {
                Some(k) => k,
                None => {
                    engine.error = Some(format!(
                        "no API key configured (set {})",
                        profile.kind.env_var()
                    ));
                    engine.streaming = false;
                    return;
                }
            };
            match profile.kind {
                meow_luna::config::ProviderKind::OpenAiCompat => {
                    Box::new(OpenAiCompatProvider::new(profile.base_url(), key))
                }
                meow_luna::config::ProviderKind::Anthropic => Box::new(AnthropicProvider::new(key)),
                meow_luna::config::ProviderKind::Gemini => {
                    Box::new(GeminiProvider::new(key, profile.model.clone()))
                }
                meow_luna::config::ProviderKind::Ollama => {
                    Box::new(OpenAiCompatProvider::new(profile.base_url(), key))
                }
                meow_luna::config::ProviderKind::Nvidia => {
                    Box::new(OpenAiCompatProvider::new(profile.base_url(), key))
                }
            }
        }
    };

    // Now it is safe to append the user turn + assistant placeholder.
    engine.session.messages.push(user_msg);
    // Placeholder assistant message that deltas append to.
    engine
        .session
        .messages
        .push(ChatMessage::text(Role::Assistant, String::new()));
    engine.session_id = engine.session.id.clone();

    match engine.luna_mode {
        LunaMode::Controlled => engine.start_controlled_turn(
            provider,
            wake,
            profile.max_tokens,
            profile.temperature,
            engine.active_skills_section.clone(),
        ),
        LunaMode::DirectChat => engine.start_direct_turn(
            provider,
            wake,
            profile.model.clone(),
            profile.temperature,
            profile.max_tokens,
            engine.active_skills_section.clone(),
        ),
    }
}

/// Pop the last assistant message (if present) and re-run the last user turn,
/// used by the UI's per-message Retry action.
pub fn retry_last_turn(engine: &mut LunaEngine, wake: WakeCallback) {
    if let Some(last) = engine.session.messages.last()
        && last.role == Role::Assistant
    {
        engine.session.messages.pop();
    }
    let last_user = engine
        .session
        .messages
        .iter()
        .rev()
        .find(|m| m.role == Role::User)
        .cloned();
    if let Some(user_msg) = last_user {
        start_turn(engine, user_msg, wake);
    }
}
