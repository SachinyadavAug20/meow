//! Luna verification command safety policy.
//!
//! Deterministic allowlist + denylist guard on `run_verification` so no
//! prompt-injected or hallucinated LLM turn can ever execute destructive
//! shell commands. Zero dependencies beyond `std`.

/// Decision returned by [`validate_verification_command`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PolicyDecision {
    /// Command is safe to execute.
    Allow,
    /// Command is blocked; `reason` explains why.
    Deny(String),
}

/// High-risk destructive patterns (case-insensitive substring match).
const DENY_PATTERNS: &[&str] = &[
    "rm -rf",
    "rm -fr",
    "sudo ",
    "git push",
    "git reset --hard",
    "mkfs",
    "dd if=",
    "chmod -r 777",
    "chmod -R 777",
    ":(){",
    "curl ",
    "wget ",
    "> /dev/sd",
    "shutdown",
    "reboot",
];

/// Explicitly blocked program/subcommand pairs (even if they look safe).
/// `cargo run` / `cargo install` can execute arbitrary code; `python3 -m`
/// with `pip` / `http.server` / `pdb` opens network or interactive access.
const BLOCKED_PAIRS: &[(&str, &str)] = &[
    ("cargo", "run"),
    ("cargo", "install"),
    ("python3", "-m pip"),
    ("python3", "-m http.server"),
    ("python3", "-m pdb"),
];

/// Shell metacharacters and redirection that must never reach a shell.
const FORBIDDEN_CHARS: &[char] = &['\n', '\r', '$', '>', '<', '(', ')', '`'];

/// Forbidden sub-strings (blocked even inside an otherwise-allowed prefix).
const FORBIDDEN_SUBS: &[&str] = &["--ext-diff", "-exec"];

/// Command chaining operators that can append denied commands.
const CHAIN_OPS: &[char] = &[';', '&', '|'];

/// Explicitly allowed (program, subcommand) pairs. Unknown commands are
/// denied by default.
const ALLOWED_PAIRS: &[(&str, &str)] = &[
    ("cargo", "test"),
    ("cargo", "check"),
    ("cargo", "clippy"),
    ("cargo", "build"),
    ("rustc", ""),
    ("pytest", ""),
    ("npm", "test"),
    ("pnpm", ""),
    ("yarn", ""),
    ("go", "test"),
    ("go", "vet"),
    ("make", ""),
    ("git", "status"),
    ("git", "diff"),
    ("git", "log"),
];

/// Normalize whitespace: collapse runs of whitespace into a single space
/// and trim, so `"rm  -rf /"` and `"rm\t-rf\t/"` both match deny patterns.
fn normalize_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Validate a verification command before it is executed.
///
/// Returns `PolicyDecision::Deny(reason)` for empty commands, high-risk
/// destructive patterns, shell metacharacters, command chaining, blocked
/// program/subcommand pairs, or unknown commands.
/// Returns `PolicyDecision::Allow` for known-safe developer verification
/// commands.
pub fn validate_verification_command(cmd: &str) -> PolicyDecision {
    let trimmed = cmd.trim();
    if trimmed.is_empty() {
        return PolicyDecision::Deny("empty command".to_string());
    }

    // Reject shell metacharacters outright.
    for ch in FORBIDDEN_CHARS {
        if trimmed.contains(*ch) {
            return PolicyDecision::Deny(format!("forbidden character '{ch}'"));
        }
    }

    // Normalize whitespace so obfuscated spacing can't bypass deny patterns.
    let normalized = normalize_ws(trimmed);
    let lower = normalized.to_lowercase();

    // Deny forbidden sub-strings (blocked even inside allowed prefixes).
    for sub in FORBIDDEN_SUBS {
        if lower.contains(sub) {
            return PolicyDecision::Deny(format!("blocked substring: {sub}"));
        }
    }

    // Deny any high-risk destructive pattern anywhere in the command.
    for pattern in DENY_PATTERNS {
        if lower.contains(pattern) {
            return PolicyDecision::Deny(format!("blocked pattern: {pattern}"));
        }
    }

    // Deny command chaining operators.
    for op in CHAIN_OPS {
        if lower.contains(*op) {
            return PolicyDecision::Deny(format!("command chaining operator '{op}' not allowed"));
        }
    }

    // Reject explicitly blocked program/subcommand pairs.
    let parts: Vec<&str> = lower.split_whitespace().collect();
    if parts.len() >= 2 {
        for (prog, subcmd) in BLOCKED_PAIRS {
            if parts[0] == *prog && parts[1..].join(" ").starts_with(subcmd) {
                return PolicyDecision::Deny(format!("blocked command: {prog} {subcmd}"));
            }
        }
    }

    // Allow only explicit (program, subcommand) pairs.
    if !parts.is_empty() {
        let prog = parts[0];
        let subcmd = if parts.len() >= 2 { parts[1] } else { "" };
        for (allowed_prog, allowed_subcmd) in ALLOWED_PAIRS {
            if prog == *allowed_prog && subcmd.starts_with(*allowed_subcmd) {
                return PolicyDecision::Allow;
            }
        }
    }

    // Unknown commands: deny by default for safety.
    PolicyDecision::Deny("command not on allowlist".to_string())
}
