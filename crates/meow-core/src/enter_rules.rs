//! Smart Enter / line-break rules, pure and language-aware.
//! `meow-core` only: no `gpui`, `tokio`, `rmpv`, or `nvim` imports.

use crate::{EditorCommand, Language, Position};

use crate::indent::{electric_dedent_triggers, should_decrease_indent};
use crate::language_rules::{IndentUnit, language_rules};

/// The matching closing character for an opening bracket.
fn closer_for(opener: char) -> char {
    match opener {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        _ => opener,
    }
}

/// Build the indent string for `levels` indent levels using the language's
/// indent unit (one tab char per level for tabs; `width` spaces per level for
/// spaces).
fn indent_string(language: Language, levels: usize) -> String {
    match language_rules(language).indent {
        IndentUnit::Tabs(_) => "\t".repeat(levels),
        IndentUnit::Spaces(w) => " ".repeat(w * levels),
    }
}

/// True when `trimmed` (comment-stripped) starts a doc-comment continuation
/// line that should keep its prefix on Enter.
fn is_doc_comment(language: Language, trimmed: &str) -> bool {
    let rules = language_rules(language);
    match rules.line_comment {
        Some("//") => trimmed.starts_with("/// ") || trimmed.starts_with("//! "),
        Some("#") => trimmed.starts_with("# "),
        Some("--") => trimmed.starts_with("-- "),
        _ => false,
    }
}

/// Extract the Markdown list marker prefix (e.g. `- `, `1. `, `> `) to reuse.
fn list_marker(trimmed: &str) -> Option<String> {
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() < 2 {
        return None;
    }
    // Ordered list: `1. `, `10. `, ...
    let mut i = 0;
    while i < chars.len() && chars[i].is_ascii_digit() {
        i += 1;
    }
    if i > 0 && i < chars.len() && chars[i] == '.' && i + 1 < chars.len() && chars[i + 1] == ' ' {
        return Some(trimmed[..=i + 1].to_string());
    }
    // Task list: `- [ ] ` / `- [x] ` (check before simple bullet).
    if chars[0] == '-' && chars.len() >= 4 && chars[1] == ' ' && chars[2] == '[' {
        let close = chars[3..].iter().position(|c| *c == ']')?;
        let end = 4 + close;
        return (chars.get(end) == Some(&' ')).then(|| chars[..=end].iter().collect());
    }
    // Simple bullet / quote: `- `, `* `, `+ `, `> `.
    if chars[1] == ' ' {
        return matches!(chars[0], '-' | '*' | '+' | '>').then(|| trimmed[..2].to_string());
    }
    None
}

/// Compute the commands for pressing Enter in Insert mode at the given cursor
/// position, or `None` to fall through to default auto-indent.
///
/// `line_str` is the full current line; `col` is the cursor column (char index);
/// `prev`/`next` are the chars before/after the cursor.
pub fn smart_enter(
    language: Language,
    line: usize,
    _col: usize,
    prev: Option<char>,
    next: Option<char>,
    line_str: &str,
) -> Option<Vec<EditorCommand>> {
    // --- Empty bracket pair expansion: {|} -> indented 3-line block -------
    if matches!(
        (prev, next),
        (Some('('), Some(')')) | (Some('['), Some(']')) | (Some('{'), Some('}'))
    ) {
        let opener = prev?;
        let closer = closer_for(opener);
        let base_indent: String = line_str
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .collect();
        let inner = format!("{base_indent}{}", indent_string(language, 1));
        let cursor_col = inner.chars().count();
        return Some(vec![
            EditorCommand::DeleteForward,
            EditorCommand::InsertText(format!("\n{inner}\n{base_indent}{closer}")),
            EditorCommand::MoveCursorTo(Position {
                line: line + 1,
                col: cursor_col,
            }),
        ]);
    }

    // --- Doc-comment continuation -----------------------------------------
    if is_doc_comment(language, line_str) {
        let prefix = match language_rules(language).line_comment {
            Some("//") => {
                if line_str.starts_with("/// ") {
                    "/// "
                } else if line_str.starts_with("//! ") {
                    "//! "
                } else {
                    "// "
                }
            }
            Some("#") => "# ",
            Some("--") => "-- ",
            _ => "",
        };
        if !prefix.is_empty() {
            return Some(vec![
                EditorCommand::InsertNewline,
                EditorCommand::InsertText(prefix.to_string()),
            ]);
        }
    }

    // --- Markdown list continuation ---------------------------------------
    if let Some(marker) = list_marker(line_str) {
        let trimmed = line_str.trim_end();
        // Empty bullet (just the marker): remove it on Enter so it does
        // not loop forever.
        if trimmed == marker.trim_end() {
            let mut cmds = Vec::new();
            for _ in 0..marker.chars().count() {
                cmds.push(EditorCommand::DeleteBackward);
            }
            cmds.push(EditorCommand::InsertNewline);
            return Some(cmds);
        }
        // Otherwise continue the marker, incrementing ordered lists.
        return Some(vec![
            EditorCommand::InsertNewline,
            EditorCommand::InsertText(next_list_marker(&marker)),
        ]);
    }

    None
}

/// Return the next ordered-list marker ("1. " -> "2. ", "9. " -> "10. ").
/// Non-ordered markers are returned unchanged.
fn next_list_marker(marker: &str) -> String {
    let digits: String = marker.chars().take_while(|c| c.is_ascii_digit()).collect();
    if !digits.is_empty()
        && marker.chars().nth(digits.len()) == Some('.')
        && let Ok(n) = digits.parse::<usize>()
    {
        return format!("{}. ", n + 1);
    }
    marker.to_string()
}

/// Electric dedent: when typing a closer (`}`, `]`, `)`) on a line whose
/// content before the cursor is only whitespace, dedent one level first.
pub fn electric_dedent_on_closer(
    language: Language,
    closer: char,
    line_before_cursor: &str,
) -> bool {
    if !matches!(closer, '}' | ']' | ')') {
        return false;
    }
    if !line_before_cursor.chars().all(|c| c.is_whitespace()) {
        return false;
    }
    // Only dedent when the closer would sit at its own indent level or deeper.
    let trimmed = line_before_cursor.trim_end();
    if trimmed.is_empty() {
        return true;
    }
    should_decrease_indent(language, trimmed)
}

/// Electric dedent keyword triggers (typing `else`, `end`, `fi`, ... on its own
/// line dedents one level).
pub fn electric_dedent_on_keyword(language: Language, line: &str) -> bool {
    let trimmed = line.trim_end();
    if trimmed.is_empty() {
        return false;
    }
    electric_dedent_triggers(language)
        .iter()
        .any(|kw| trimmed == *kw || trimmed.starts_with(kw))
}

/// Columns to remove on soft-tab Backspace: deletes back to the previous tab
/// stop, never fewer than one space and never past column 0.
pub fn soft_tab_backspace_cols(col: usize, language: Language) -> usize {
    if col == 0 {
        return 0;
    }
    let width = language_rules(language).indent_width().max(1);
    let target = ((col - 1) / width) * width;
    col.saturating_sub(target).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_bracket_pair_expands() {
        let cmds = smart_enter(Language::Rust, 0, 12, Some('{'), Some('}'), "    fn f() {}")
            .expect("smart_enter should expand {}");
        assert_eq!(cmds.len(), 3);
        assert!(matches!(cmds[0], EditorCommand::DeleteForward));
        assert!(matches!(
            &cmds[1],
            EditorCommand::InsertText(s) if s == "\n        \n    }"
        ));
        assert!(matches!(
            cmds[2],
            EditorCommand::MoveCursorTo(Position { line: 1, col: 8 })
        ));
    }

    #[test]
    fn empty_bracket_pair_uses_language_indent() {
        // Go uses tabs: base_indent 0, unit 1 tab -> "\n\t\n}".
        let cmds = smart_enter(Language::Go, 0, 8, Some('{'), Some('}'), "fn f() {}").unwrap();
        assert!(matches!(cmds[0], EditorCommand::DeleteForward));
        assert!(matches!(
            &cmds[1],
            EditorCommand::InsertText(s) if s == "\n\t\n}"
        ));
        assert!(matches!(
            cmds[2],
            EditorCommand::MoveCursorTo(Position { line: 1, col: 1 })
        ));
    }

    #[test]
    fn doc_comment_continues() {
        let cmds = smart_enter(Language::Rust, 0, 9, Some('o'), None, "/// hello");
        assert!(cmds.is_some());
        let cmds = cmds.unwrap();
        assert!(matches!(cmds[0], EditorCommand::InsertNewline));
        assert!(matches!(cmds[1], EditorCommand::InsertText(ref s) if s == "/// "));
    }

    #[test]
    fn markdown_bullet_continues() {
        let cmds = smart_enter(Language::Markdown, 0, 7, Some('t'), None, "- item");
        assert!(cmds.is_some());
        let cmds = cmds.unwrap();
        assert!(matches!(cmds[1], EditorCommand::InsertText(ref s) if s == "- "));
    }

    #[test]
    fn markdown_ordered_list_increments() {
        let cmds = smart_enter(Language::Markdown, 0, 9, Some('t'), None, "1. first");
        assert!(cmds.is_some());
        let cmds = cmds.unwrap();
        assert!(matches!(cmds[1], EditorCommand::InsertText(ref s) if s == "2. "));
    }

    #[test]
    fn electric_dedent_on_closer_works() {
        assert!(electric_dedent_on_closer(Language::Rust, '}', "    "));
        assert!(!electric_dedent_on_closer(Language::Rust, '}', "    foo"));
        assert!(!electric_dedent_on_closer(Language::Rust, 'x', "    "));
    }

    #[test]
    fn electric_dedent_on_keyword_works() {
        assert!(electric_dedent_on_keyword(Language::Python, "else:"));
        assert!(electric_dedent_on_keyword(Language::Lua, "end"));
        assert!(!electric_dedent_on_keyword(Language::Python, "return x"));
    }

    #[test]
    fn soft_tab_backspace_cols_works() {
        assert_eq!(soft_tab_backspace_cols(6, Language::Rust), 2);
        assert_eq!(soft_tab_backspace_cols(4, Language::Rust), 4);
        assert_eq!(soft_tab_backspace_cols(1, Language::Rust), 1);
        assert_eq!(soft_tab_backspace_cols(0, Language::Rust), 0);
        assert_eq!(soft_tab_backspace_cols(5, Language::Go), 1);
    }
}
