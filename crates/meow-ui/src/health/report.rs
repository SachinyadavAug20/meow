//! Health report section builders.
//!
//! Pure helpers that assemble each section of the [`HealthReport`] from the
//! current editor state. Kept in a separate file so `health/mod.rs` stays
//! under the 300 LOC cap.

use crate::health::HealthReport;
use crate::responsive::ViewportTier;
use crate::view::EditorView;
use meow_core::large_file::LargeFileMode;
use std::collections::BTreeMap;
use std::env;

/// Build the full health report from the current editor state.
pub(super) fn build_health_report(view: &EditorView, win_w: f32) -> HealthReport {
    HealthReport {
        app: build_app_info(view, win_w),
        config: build_config_status(view),
        lsp: build_lsp_info(view),
        ai: build_ai_info(view),
    }
}

/// Static config file names probed by the health report.
const CONFIG_FILES: [&str; 4] = ["config.toml", "luna.toml", "keymap.toml", "policy.toml"];

/// App & Build section.
fn build_app_info(view: &EditorView, win_w: f32) -> crate::health::AppInfo {
    let theme = view.theme_engine.active_id().to_string();
    let buffers = &view.session.workspace.buffers;
    let large_file_buffers = buffers
        .iter()
        .filter(|b| b.large_file_mode != LargeFileMode::Normal)
        .count();
    crate::health::AppInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        theme,
        viewport_tier: format!("{:?}", ViewportTier::from_width(win_w)),
        open_buffers: buffers.len(),
        large_file_buffers,
    }
}

/// Config & Security section.
fn build_config_status(view: &EditorView) -> crate::health::ConfigStatus {
    let root_dir = view.session.workspace.root_dir.as_deref();
    let mut files = BTreeMap::new();
    for name in CONFIG_FILES {
        files.insert(name.to_string(), config_file_status(name, root_dir));
    }
    let keymap_conflicts = view
        .session
        .workspace
        .root_dir
        .as_deref()
        .and_then(|root| std::fs::read_to_string(root.join(".meow").join("keymaps.toml")).ok())
        .map(|contents| {
            contents
                .lines()
                .filter(|l| l.trim_start().starts_with("//"))
                .count()
        })
        .unwrap_or(0);
    crate::health::ConfigStatus {
        files,
        keymap_conflicts,
    }
}

fn config_home_dir() -> Option<std::path::PathBuf> {
    std::env::var_os("HOME").map(|home| std::path::PathBuf::from(home).join(".config").join("meow"))
}

fn config_file_status(name: &str, root_dir: Option<&std::path::Path>) -> String {
    // Global config lives under ~/.config/meow; workspace config under
    // <root>/.meow. Probe both.
    let global = config_home_dir()
        .as_ref()
        .map(|p| p.join(name))
        .filter(|p| p.exists())
        .is_some();
    let workspace = root_dir.is_some_and(|r| r.join(".meow").join(name).exists());
    match (global, workspace) {
        (true, true) => "Active (global + workspace)".to_string(),
        (true, false) => "Active (global)".to_string(),
        (false, true) => "Active (workspace)".to_string(),
        (false, false) => "Default (not present)".to_string(),
    }
}

/// LSP section.
fn build_lsp_info(view: &EditorView) -> crate::health::LspInfo {
    let mut servers = BTreeMap::new();
    for (lang, server) in &view.session.lsp_state.active_servers {
        servers.insert(lang.clone(), server.clone());
    }
    crate::health::LspInfo { servers }
}

/// AI & Governance section. Summary-only; no keys or prompts.
fn build_ai_info(view: &EditorView) -> crate::health::AiInfo {
    let model = view.luna_ui.settings_model.clone();
    let local_only = view.luna_ui.settings_local_only;
    let provider = if model.is_empty() {
        "Not configured".to_string()
    } else {
        "Configured (BYOK)".to_string()
    };
    let policy_status = read_policy_status();
    crate::health::AiInfo {
        provider,
        model: if model.is_empty() {
            "—".to_string()
        } else {
            model
        },
        local_only,
        policy: policy_status,
        context_shield: false,
        ai_usage: read_ai_usage_totals(),
    }
}

/// Summarize the enterprise policy file (`~/.config/meow/policy.toml`) without
/// exposing any secrets.
fn read_policy_status() -> String {
    let Some(dir) = config_home_dir() else {
        return "Not Present".to_string();
    };
    let path = dir.join("policy.toml");
    let contents = match std::fs::read_to_string(&path) {
        Ok(c) => c,
        Err(_) => return "Not Present".to_string(),
    };
    if contents.contains("disable_ai = true") {
        return "AI disabled by policy".to_string();
    }
    if contents.contains("force_local_only = true") {
        return "Local-only enforced by policy".to_string();
    }
    if contents.contains("allowed_providers") {
        return "Provider allowlist active".to_string();
    }
    "Present (permissive)".to_string()
}

/// Read aggregated `ai_usage.jsonl` totals, redacting everything but counts.
fn read_ai_usage_totals() -> crate::health::AiUsageTotals {
    let Some(path) = ai_usage_path() else {
        return crate::health::AiUsageTotals::default();
    };
    let Ok(contents) = std::fs::read_to_string(&path) else {
        return crate::health::AiUsageTotals::default();
    };
    let mut turns = 0usize;
    let mut prompt_tokens = 0usize;
    let mut completion_tokens = 0usize;
    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        turns += 1;
        // Best-effort token extraction without exposing prompt contents.
        if let Some(idx) = line.find("\"prompt_tokens\"")
            && let Some(num) = extract_number_after(idx, line)
        {
            prompt_tokens = prompt_tokens.saturating_add(num);
        }
        if let Some(idx) = line.find("\"completion_tokens\"")
            && let Some(num) = extract_number_after(idx, line)
        {
            completion_tokens = completion_tokens.saturating_add(num);
        }
    }
    crate::health::AiUsageTotals {
        turns,
        prompt_tokens,
        completion_tokens,
    }
}

fn ai_usage_path() -> Option<std::path::PathBuf> {
    config_home_dir().map(|p| p.join("ai_usage.jsonl"))
}

fn extract_number_after(idx: usize, line: &str) -> Option<usize> {
    let start = line[idx..].find(':')? + idx + 1;
    let rest = &line[start..];
    let end = rest
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(rest.len());
    rest[..end].trim().parse::<usize>().ok()
}
