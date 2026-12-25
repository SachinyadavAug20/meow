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

/// Split a command line into arguments, honoring double-quoting so that
/// quoted flags like `git log --format="%h %s"` stay a single argument rather
/// than being split on the inner spaces.
pub(crate) fn shell_split(cmd: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut escaped = false;
    for ch in cmd.chars() {
        if escaped {
            cur.push(ch);
            escaped = false;
            continue;
        }
        if ch == '\\' && in_quotes {
            escaped = true;
            continue;
        }
        if ch == '"' {
            in_quotes = !in_quotes;
            continue;
        }
        if !in_quotes && ch.is_whitespace() {
            if !cur.is_empty() {
                parts.push(cur.clone());
                cur.clear();
            }
            continue;
        }
        cur.push(ch);
    }
    if !cur.is_empty() {
        parts.push(cur);
    }
    parts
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

    // Shell-aware splitting so quoted flags are preserved as one argument.
    let parts = shell_split(trimmed);
    // Normalize whitespace so obfuscated spacing can't bypass deny patterns.
    let normalized = parts.join(" ");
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
    if parts.len() >= 2 {
        let prog = parts[0].to_lowercase();
        let rest = parts[1..].join(" ").to_lowercase();
        for (prog_b, subcmd_b) in BLOCKED_PAIRS {
            if prog == *prog_b && rest.starts_with(subcmd_b) {
                return PolicyDecision::Deny(format!("blocked command: {prog_b} {subcmd_b}"));
            }
        }
    }

    // Allow only explicit (program, subcommand) pairs. Subcommand matching is
    // exact for non-empty subcommands; an empty allowed subcommand matches any
    // subcommand (and no subcommand) for that program.
    if !parts.is_empty() {
        let prog = parts[0].to_lowercase();
        let subcmd = if parts.len() >= 2 {
            parts[1].to_lowercase()
        } else {
            String::new()
        };
        for (allowed_prog, allowed_subcmd) in ALLOWED_PAIRS {
            if prog == *allowed_prog && (allowed_subcmd.is_empty() || subcmd == *allowed_subcmd) {
                return PolicyDecision::Allow;
            }
        }
    }

    // Unknown commands: deny by default for safety.
    PolicyDecision::Deny("command not on allowlist".to_string())
}
