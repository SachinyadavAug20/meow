//! Fill-in-the-Middle (FIM) ghost-completion helpers.
//!
//! Pure `std`, zero dependencies. Builds a bounded FIM prompt from the text
//! before and after the cursor, cleans a model response back into insertable
//! text, and decides whether FIM may run for a given file under the corporate
//! guardrails. All functions are UTF-8 char-boundary safe.

use std::path::Path;

use crate::config::LunaConfig;
use crate::security::ContextShield;
use crate::{Policy, effective_local_only};

/// Why FIM is blocked for a given file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FimBlocked {
    /// The user has not opted in (`fim_enabled == false`).
    Disabled,
    /// No provider API key is configured.
    NoProvider,
    /// Corporate policy disables outbound AI.
    AiDisabledByPolicy,
    /// The configured provider is not in the policy allowlist.
    ProviderNotAllowed,
    /// The file is sensitive and shielded from AI context.
    Shielded,
}

/// Build a FIM (fill-in-the-middle) prompt from the text before (`prefix`) and
/// after (`suffix`) the cursor, bounded to `max_chars` total context.
///
/// The prefix is taken from the end (closest to the cursor) and the suffix
/// from the start, so the most relevant context is preserved when the budget
/// is tight. Returned string uses the suffix-prefix-middle convention:
///   `<PRE>{suffix}<SUF>{prefix}<MID>`
///
/// UTF-8 char-boundary safe: clamping never splits a multi-byte character.
pub fn build_fim_prompt(prefix: &str, suffix: &str, _language: &str, max_chars: usize) -> String {
    // Budget the context: half for prefix, half for suffix, rounded down.
    let prefix_budget = max_chars / 2;
    let suffix_budget = max_chars.saturating_sub(prefix_budget);

    let prefix_tail = clamp_chars_end(prefix, prefix_budget);
    let suffix_head = clamp_chars_start(suffix, suffix_budget);

    format!("<PRE>{suffix_head}<SUF>{prefix_tail}<MID>")
}

/// Clamp `s` to at most `n` chars, keeping the END (tail), char-boundary safe.
fn clamp_chars_end(s: &str, n: usize) -> &str {
    let total = s.chars().count();
    if total <= n {
        return s;
    }
    // Drop the first `total - n` chars, keep the last `n`.
    let skip = total - n;
    for (count, (i, _)) in s.char_indices().enumerate() {
        if count == skip {
            return &s[i..];
        }
    }
    s
}

/// Clamp `s` to at most `n` chars, keeping the START (head), char-boundary safe.
fn clamp_chars_start(s: &str, n: usize) -> &str {
    if s.chars().count() <= n {
        return s;
    }
    let mut cut = 0usize;
    for (count, (i, ch)) in s.char_indices().enumerate() {
        if count == n {
            break;
        }
        cut = i + ch.len_utf8();
    }
    &s[..cut]
}

/// Strip accidental markdown code fences / surrounding backticks from a model
/// response and normalize line endings, returning clean insertable text.
pub fn clean_fim_response(raw: &str) -> String {
    let text = raw.replace("\r\n", "\n").replace('\r', "\n");
    let text = strip_code_fences(text);
    // Collapse a single leading/trailing fence remnant but keep internal code
    // blocks verbatim (the model should not emit them for FIM, but be safe).
    let trimmed = text.trim();
    let trimmed = if trimmed.starts_with("```") && trimmed.ends_with("```") {
        &trimmed[3..trimmed.len() - 3]
    } else {
        trimmed
    };
    trimmed.to_string()
}

/// Remove a pair of surrounding markdown code fences if present.
fn strip_code_fences(text: String) -> String {
    let mut lines: Vec<&str> = text.lines().collect();
    if lines
        .first()
        .is_some_and(|l| l.trim_start().starts_with("```"))
        && lines
            .last()
            .is_some_and(|l| l.trim_start().starts_with("```"))
    {
        lines.remove(0);
        lines.pop();
    }
    lines.join("\n")
}

/// Split the ghost text at the end of its next word/token, returning
/// `(accept, remainder)`. `accept` is the text to insert now (up to and
/// including the next word), and `remainder` is the rest kept live for a
/// subsequent partial accept. UTF-8 char-boundary safe.
///
/// A "word" is a run of alphanumeric/underscore characters; leading
/// non-word characters (whitespace, punctuation) are included in `accept`
/// so cursor placement stays correct.
pub fn next_word_slice(ghost: &str) -> (&str, &str) {
    let chars: Vec<char> = ghost.chars().collect();
    let mut i = 0usize;
    // Consume leading non-word characters.
    while i < chars.len() && !chars[i].is_alphanumeric() && chars[i] != '_' {
        i += 1;
    }
    // Consume the word run.
    while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
        i += 1;
    }
    let byte = chars.iter().take(i).map(|c| c.len_utf8()).sum();
    (&ghost[..byte], &ghost[byte..])
}

/// Guardrail gate: decide whether FIM may run for `path`.
///
/// Verifies `fim_enabled == true`, a provider is configured, the policy allows
/// AI and the provider, and the shield does not block the file.
pub fn can_run_fim(
    path: &Path,
    fim_enabled: bool,
    config: &LunaConfig,
    policy: &Policy,
    shield: &ContextShield,
) -> Result<(), FimBlocked> {
    if !fim_enabled {
        return Err(FimBlocked::Disabled);
    }
    if !config.is_configured() {
        return Err(FimBlocked::NoProvider);
    }
    if policy.disable_ai {
        return Err(FimBlocked::AiDisabledByPolicy);
    }
    if let Some(profile) = config.profile() {
        if !policy.provider_allowed(profile.kind.label()) {
            return Err(FimBlocked::ProviderNotAllowed);
        }
        // Enterprise guardrail: under Local-Only mode (policy or user toggle),
        // only loopback hosts may be reached. Block a remote provider host.
        if effective_local_only(policy, config.local_only)
            && let Err(_) = crate::url_validation::validate_loopback_url(profile.base_url())
        {
            return Err(FimBlocked::ProviderNotAllowed);
        }
    }
    if shield.is_blocked(path).is_some() {
        return Err(FimBlocked::Shielded);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ProviderProfile;
    use crate::security::ContextShield;
    use std::path::PathBuf;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    fn permissive() -> (LunaConfig, Policy, ContextShield) {
        let cfg = LunaConfig::default();
        let p = ProviderProfile {
            api_key: Some("sk-test1234567890abcdef".to_string()),
            ..Default::default()
        };
        let mut cfg = cfg;
        cfg.set_profile("default", p);
        (cfg, Policy::default(), ContextShield::new())
    }

    #[test]
    fn prompt_uses_suffix_prefix_mid_order() {
        let out = build_fim_prompt("prefix here", "suffix here", "rust", 100);
        assert!(out.starts_with("<PRE>suffix here<SUF>prefix here<MID>"));
    }

    #[test]
    fn prompt_clamps_prefix_tail() {
        let long_prefix = "a".repeat(200);
        let out = build_fim_prompt(&long_prefix, "short", "rust", 20);
        assert!(out.len() <= 60); // <PRE> + <SUF> + <MID> + bounded context
        assert!(out.ends_with("<MID>"));
        // The prefix portion kept is the LAST `prefix_budget` chars.
        assert!(out.contains("aaaaaaaaaa"));
    }

    #[test]
    fn prompt_char_boundary_safe() {
        let prefix = "héllo wörld";
        let out = build_fim_prompt(prefix, "suffix", "rust", 100);
        assert!(out.contains("héllo wörld"));
    }

    #[test]
    fn clean_fim_response_strips_fences() {
        let raw = "```rust\nlet x = 1;\n```";
        assert_eq!(clean_fim_response(raw), "let x = 1;");
    }

    #[test]
    fn clean_fim_response_normalizes_line_endings() {
        assert_eq!(clean_fim_response("a\r\nb\r\nc"), "a\nb\nc");
    }

    #[test]
    fn next_word_slice_ascii() {
        let (accept, rem) = next_word_slice("hello world");
        assert_eq!(accept, "hello");
        assert_eq!(rem, " world");
    }

    #[test]
    fn next_word_slice_unicode() {
        let (accept, rem) = next_word_slice("héllo世界");
        assert_eq!(accept, "héllo世界");
        assert_eq!(rem, "");
    }

    #[test]
    fn next_word_slice_leading_punctuation() {
        let (accept, rem) = next_word_slice("   foo bar");
        assert_eq!(accept, "   foo");
        assert_eq!(rem, " bar");
    }

    #[test]
    fn can_run_fim_blocks_when_disabled() {
        let (config, policy, shield) = permissive();
        assert_eq!(
            can_run_fim(&p("src/main.rs"), false, &config, &policy, &shield),
            Err(FimBlocked::Disabled)
        );
    }

    #[test]
    fn can_run_fim_blocks_no_provider() {
        let (_config, policy, shield) = permissive();
        let empty = LunaConfig::default();
        assert_eq!(
            can_run_fim(&p("src/main.rs"), true, &empty, &policy, &shield),
            Err(FimBlocked::NoProvider)
        );
    }

    #[test]
    fn can_run_fim_blocks_dotenv() {
        let (config, policy, shield) = permissive();
        assert_eq!(
            can_run_fim(&p(".env"), true, &config, &policy, &shield),
            Err(FimBlocked::Shielded)
        );
    }

    #[test]
    fn can_run_fim_allows_normal_file() {
        let (config, policy, shield) = permissive();
        assert!(can_run_fim(&p("src/main.rs"), true, &config, &policy, &shield).is_ok());
    }

    #[test]
    fn clamp_empty() {
        assert_eq!(clamp_chars_end("", 5), "");
        assert_eq!(clamp_chars_start("", 5), "");
    }
}
