//! Pure `:ex` command suggestion catalog and filtering.
//!
//! Zero `gpui`/`meow-lsp`/`tokio` dependencies. Every entry maps to a real,
//! working command handled in `crates/meow-engine/src/vim/command_exec.rs` —
//! no fake or unimplemented suggestions. The UI layer renders the results in
//! `crates/meow-ui/src/overlays_ex_suggest.rs`.

/// A single ex-command suggestion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExSuggestion {
    /// The command text as typed after `:` (e.g. `"w"`, `"wq"`, `"e"`).
    pub cmd: &'static str,
    /// Optional args hint shown in muted text (e.g. `"<file>"`).
    pub args: &'static str,
    /// Short beginner-friendly description.
    pub summary: &'static str,
}

/// All real ex commands handled by `VimEngine::execute_command`, ordered so
/// the most useful everyday commands appear first for an empty query.
pub const EX_COMMANDS: &[ExSuggestion] = &[
    ExSuggestion {
        cmd: "w",
        args: "",
        summary: "Save the current buffer",
    },
    ExSuggestion {
        cmd: "q",
        args: "",
        summary: "Quit the editor",
    },
    ExSuggestion {
        cmd: "wq",
        args: "",
        summary: "Save and quit",
    },
    ExSuggestion {
        cmd: "q!",
        args: "",
        summary: "Quit without saving",
    },
    ExSuggestion {
        cmd: "e",
        args: "<file>",
        summary: "Open / reload a file",
    },
    ExSuggestion {
        cmd: "sort",
        args: "",
        summary: "Sort the selected lines lexicographically",
    },
    ExSuggestion {
        cmd: "Format",
        args: "",
        summary: "Format the document via LSP",
    },
    ExSuggestion {
        cmd: "ReloadConfig",
        args: "",
        summary: "Reload global + workspace config",
    },
    ExSuggestion {
        cmd: "bn",
        args: "",
        summary: "Switch to the next buffer",
    },
    ExSuggestion {
        cmd: "bp",
        args: "",
        summary: "Switch to the previous buffer",
    },
    ExSuggestion {
        cmd: "bd",
        args: "",
        summary: "Close the current buffer",
    },
    ExSuggestion {
        cmd: "wa",
        args: "",
        summary: "Save all buffers",
    },
    ExSuggestion {
        cmd: "wqa",
        args: "",
        summary: "Save all buffers and quit",
    },
    ExSuggestion {
        cmd: "help",
        args: "",
        summary: "Open the help / tutor buffer",
    },
    ExSuggestion {
        cmd: "noh",
        args: "",
        summary: "Clear search highlighting",
    },
    ExSuggestion {
        cmd: "theme",
        args: "<name>",
        summary: "Set the UI theme",
    },
    ExSuggestion {
        cmd: "config",
        args: "",
        summary: "Open the user config",
    },
    ExSuggestion {
        cmd: "set",
        args: "<option>",
        summary: "Set an editor option",
    },
    ExSuggestion {
        cmd: "s",
        args: "/pat/repl/",
        summary: "Substitute text on the current line",
    },
    ExSuggestion {
        cmd: "%s",
        args: "/pat/repl/",
        summary: "Substitute text in the whole buffer",
    },
    ExSuggestion {
        cmd: "r",
        args: "<file>",
        summary: "Insert a file at the cursor",
    },
    ExSuggestion {
        cmd: "saveas",
        args: "<path>",
        summary: "Save the buffer to a new path",
    },
    ExSuggestion {
        cmd: "!",
        args: "<shell-cmd>",
        summary: "Run a shell command",
    },
    ExSuggestion {
        cmd: "wa",
        args: "",
        summary: "Save all buffers and quit",
    },
];

/// Top commands shown when the query is empty, so learners immediately see
/// options the moment they press `:`.
const TOP_COMMANDS: &[&str] = &["w", "q", "wq", "q!", "e", "sort", "Format", "ReloadConfig"];

/// Filter `EX_COMMANDS` by a raw user query (the text after `:`).
///
/// - Strips leading `:` and whitespace.
/// - Empty query returns the top `max_results` everyday commands.
/// - Non-empty query scores: exact prefix → case-insensitive prefix → substring
///   match in `cmd` or `summary`.
/// - Purely-digit queries (e.g. `:42`) return no command matches so line
///   jumping stays frictionless.
pub fn suggest_ex_commands(raw_input: &str, max_results: usize) -> Vec<&'static ExSuggestion> {
    let q = raw_input.strip_prefix(':').unwrap_or(raw_input).trim();

    // Purely-digit queries are line jumps, not command matches.
    if !q.is_empty() && q.chars().all(|c| c.is_ascii_digit()) {
        return Vec::new();
    }

    if q.is_empty() {
        return TOP_COMMANDS
            .iter()
            .filter_map(|c| EX_COMMANDS.iter().find(|e| e.cmd == *c))
            .take(max_results)
            .collect();
    }

    let mut scored: Vec<(u8, &'static ExSuggestion)> = Vec::new();
    for ex in EX_COMMANDS {
        let score = score_match(q, ex);
        if score > 0 {
            scored.push((score, ex));
        }
    }
    scored.sort_by_key(|a| std::cmp::Reverse(a.0));
    scored
        .into_iter()
        .map(|(_, e)| e)
        .take(max_results)
        .collect()
}

/// Score a query against a suggestion. Higher = better match.
///
/// Returns 0 when there is no match.
fn score_match(query: &str, ex: &ExSuggestion) -> u8 {
    let q = query.to_ascii_lowercase();
    let cmd = ex.cmd.to_ascii_lowercase();
    let summary = ex.summary.to_ascii_lowercase();

    // Exact prefix on the command: best.
    if cmd.starts_with(&q) {
        return 3;
    }
    // Case-insensitive prefix already covered above since both are lowercased.
    // Substring match in command.
    if cmd.contains(&q) {
        return 2;
    }
    // Substring match in summary.
    if summary.contains(&q) {
        return 1;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_query_returns_top_commands() {
        let res = suggest_ex_commands("", 10);
        let labels: Vec<&str> = res.iter().map(|e| e.cmd).collect();
        assert_eq!(
            labels,
            vec!["w", "q", "wq", "q!", "e", "sort", "Format", "ReloadConfig"]
        );
    }

    #[test]
    fn prefix_match_ranks_w_first() {
        let res = suggest_ex_commands("w", 10);
        let labels: Vec<&str> = res.iter().map(|e| e.cmd).collect();
        assert_eq!(labels[0], "w");
        assert!(labels.contains(&"wq"));
        assert!(labels.contains(&"wa"));
    }

    #[test]
    fn case_insensitive_prefix() {
        let res = suggest_ex_commands("relo", 10);
        assert_eq!(res[0].cmd, "ReloadConfig");
    }

    #[test]
    fn substring_in_summary() {
        let res = suggest_ex_commands("save", 10);
        let labels: Vec<&str> = res.iter().map(|e| e.cmd).collect();
        assert!(labels.contains(&"w"));
        assert!(labels.contains(&"saveas"));
    }

    #[test]
    fn max_results_cap_holds() {
        let res = suggest_ex_commands("", 3);
        assert_eq!(res.len(), 3);
    }

    #[test]
    fn digit_query_returns_none() {
        let res = suggest_ex_commands("42", 10);
        assert!(res.is_empty());
    }

    #[test]
    fn colon_prefix_stripped() {
        let res = suggest_ex_commands(":w", 10);
        assert!(!res.is_empty());
        assert_eq!(res[0].cmd, "w");
    }
}
