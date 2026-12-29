//! Zero-content AI usage ledger.
//!
//! Appends one JSONL record per completed AI turn to
//! `~/.local/state/meow/ai_usage.jsonl`. Records contain only non-content
//! telemetry (provider, model, timestamps, token counts, latency, secrets
// redacted). Prompt text, code snippets, filenames, and API keys are NEVER
//! stored.
//!
//! Pure `std` + `serde`: zero `gpui`, `tokio`, `rmpv`, `nvim`.

use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Path to the usage ledger: `~/.local/state/meow/ai_usage.jsonl`.
pub fn ledger_path() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| {
        let mut p = PathBuf::from(home);
        p.push(".local/state/meow");
        p.push("ai_usage.jsonl");
        p
    })
}

/// A single zero-content usage record. Serialized to one JSONL line per turn.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageRecord {
    pub timestamp_utc: String,
    pub provider: String,
    pub model: String,
    pub local_only: bool,
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub latency_ms: u64,
    pub secrets_redacted: u32,
}

impl UsageRecord {
    pub fn new(
        provider: &str,
        model: &str,
        local_only: bool,
        prompt_tokens: u32,
        completion_tokens: u32,
        latency_ms: u64,
        secrets_redacted: u32,
    ) -> Self {
        let timestamp_utc = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs().to_string())
            .unwrap_or_default();
        Self {
            timestamp_utc,
            provider: provider.to_string(),
            model: model.to_string(),
            local_only,
            prompt_tokens,
            completion_tokens,
            latency_ms,
            secrets_redacted,
        }
    }
}

/// Append a single usage record to the ledger file at `path`, creating parent
/// dirs with `0700` and the file with `0600` Unix permissions. Silently
/// no-ops on I/O error.
pub fn append_record_to(path: &Path, record: &UsageRecord) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(parent, fs::Permissions::from_mode(0o700));
        }
    }
    let line = serde_json::to_string(record).unwrap_or_default();
    if let Ok(mut file) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{line}");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = file.set_permissions(fs::Permissions::from_mode(0o600));
        }
    }
}

/// Append a single usage record to the default ledger path.
pub fn append_record(record: &UsageRecord) {
    let Some(path) = ledger_path() else {
        return;
    };
    append_record_to(&path, record);
}

/// Aggregate all records in the ledger at `path` into a summary.
pub fn load_summary_from(path: &Path) -> UsageSummary {
    let mut summary = UsageSummary::default();
    let Ok(contents) = fs::read_to_string(path) else {
        return summary;
    };
    let mut by_pm: std::collections::HashMap<String, UsageSummary> =
        std::collections::HashMap::new();
    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(record): Result<UsageRecord, _> = serde_json::from_str(line) else {
            continue;
        };
        summary.total_turns += 1;
        summary.total_prompt_tokens += record.prompt_tokens;
        summary.total_completion_tokens += record.completion_tokens;
        summary.total_secrets_redacted += record.secrets_redacted;
        let key = format!("{} {}", record.provider, record.model);
        let entry = by_pm.entry(key).or_default();
        entry.total_turns += 1;
        entry.total_prompt_tokens += record.prompt_tokens;
        entry.total_completion_tokens += record.completion_tokens;
        entry.total_secrets_redacted += record.secrets_redacted;
    }
    let mut by_provider_model: Vec<(String, UsageSummary)> = by_pm.into_iter().collect();
    by_provider_model.sort_by_key(|a| std::cmp::Reverse(a.1.total_turns));
    summary.by_provider_model = by_provider_model;
    summary
}

/// Aggregate all records in the default ledger into a summary.
pub fn load_summary() -> UsageSummary {
    let Some(path) = ledger_path() else {
        return UsageSummary::default();
    };
    load_summary_from(&path)
}

/// Aggregated usage summary across all recorded turns.
#[derive(Debug, Clone, Default)]
pub struct UsageSummary {
    pub total_turns: usize,
    pub total_prompt_tokens: u32,
    pub total_completion_tokens: u32,
    pub total_secrets_redacted: u32,
    /// Keyed by `"provider model"`, sorted by turn count descending.
    pub by_provider_model: Vec<(String, UsageSummary)>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_serializes_only_allowed_fields() {
        let record = UsageRecord::new("NVIDIA NIM", "nvidia/nemotron", true, 120, 80, 450, 2);
        let json = serde_json::to_string(&record).unwrap();
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        let obj = value.as_object().expect("record serializes to an object");
        let allowed = [
            "timestamp_utc",
            "provider",
            "model",
            "local_only",
            "prompt_tokens",
            "completion_tokens",
            "latency_ms",
            "secrets_redacted",
        ];
        assert_eq!(obj.len(), allowed.len());
        for key in allowed {
            assert!(obj.contains_key(key), "missing field {key}");
        }
        // No secret/prompt/content fields may be present.
        for forbidden in [
            "prompt_text",
            "code",
            "filename",
            "file",
            "api_key",
            "apikey",
            "secret_text",
            "raw_secret",
        ] {
            assert!(
                !obj.contains_key(forbidden),
                "forbidden field present: {forbidden}"
            );
        }
    }

    #[test]
    fn summary_aggregates_records() {
        let dir = std::env::temp_dir().join(format!("meow-usage-test-{}", std::process::id()));
        let path = dir.join("ai_usage.jsonl");
        let r1 = UsageRecord::new("Ollama", "llama3", true, 100, 50, 100, 0);
        let r2 = UsageRecord::new("Ollama", "llama3", true, 200, 150, 200, 3);
        let r3 = UsageRecord::new("NVIDIA NIM", "nemotron", false, 50, 25, 50, 1);
        append_record_to(&path, &r1);
        append_record_to(&path, &r2);
        append_record_to(&path, &r3);
        let summary = load_summary_from(&path);
        assert_eq!(summary.total_turns, 3);
        assert_eq!(summary.total_prompt_tokens, 350);
        assert_eq!(summary.total_completion_tokens, 225);
        assert_eq!(summary.total_secrets_redacted, 4);
        assert_eq!(summary.by_provider_model.len(), 2);
        let ollama = summary
            .by_provider_model
            .iter()
            .find(|(k, _)| k == "Ollama llama3")
            .unwrap();
        assert_eq!(ollama.1.total_turns, 2);
        assert_eq!(ollama.1.total_secrets_redacted, 3);
    }
}
