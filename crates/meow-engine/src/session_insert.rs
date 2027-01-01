//! Insert-mode auto-pairs handling for EditorSession.
//!
//! Kept separate from `session.rs` to stay under the 300 LOC cap.
//!
//! Smart auto-pairs: typing an opening delimiter `(`, `[`, `{`, `"`, `'`, `` ` ``
//! inserts the matching pair and leaves the cursor *strictly between* the two
//! characters. Typing a closing delimiter when the cursor already sits before
//! that same character skips over it (overtype). Backspace deletes an empty
//! pair atomically. Enter inside an empty bracket pair `{|}`, `(|)`, `[|]`
//! splits it onto cleanly indented lines.
//!
//! Smart context guards prevent annoying false auto-closes:
//! - Brackets `(`, `[`, `{` never close before an alphanumeric character or `_`.
//! - Quotes never close before an alphanumeric character or `_`, after an
//!   unescaped backslash, or when the line already has an odd number of
//!   unescaped quotes of that type. `'` additionally never closes after
//!   alphanumeric, `_`, `&`, or `<` (Rust lifetimes, English contractions).

use crate::session::EditorSession;
use meow_core::language_rules::{IndentUnit, language_rules};
use meow_core::{EditorCommand, KeyInput, Selection};

impl EditorSession {
    /// Handle auto-pairs for Insert mode. Returns `Some(commands)` when the
    /// key triggers auto-pair behavior, otherwise `None` to fall through to
    /// normal insert handling.
    pub(crate) fn handle_insert_autopairs(&mut self, key: &KeyInput) -> Option<Vec<EditorCommand>> {
        let buf = self.workspace.active_buffer_mut()?;
        let language = buf.language;
        let pos = buf.cursor_position();
        let line = pos.line;
        let col = pos.col;
        let line_str = buf.line_str(line).unwrap_or_default();
        let next_char = line_str.chars().nth(col);
        let prev_char = line_str.chars().nth(col.saturating_sub(1));

        // --- Closing delimiters: skip over (overtype) when the cursor sits
        // directly before the same closing character (both empty `(|)` and
        // non-empty `(name|)` pairs).
        if let Some(c) = next_char
            && matches!(key, KeyInput::Char(k) if *k == c)
            && matches!(c, ')' | ']' | '}' | '"' | '\'' | '`')
        {
            return Some(vec![EditorCommand::MoveCursor(
                meow_core::MoveDirection::Right,
                1,
            )]);
        }

        // `col` is a character index; build the text before the cursor char by
        // char so we never slice a multi-byte character at a non-boundary.
        let line_before_cursor: String = line_str.chars().take(col).collect();

        // --- Surround selection: wrap the active selection in a matching pair
        // (single undo step). E.g. `abc` selected, typing `(` yields `(abc|)`.
        if let KeyInput::Char(opener) = key {
            let closer = match opener {
                '(' => Some(')'),
                '[' => Some(']'),
                '{' => Some('}'),
                '"' => Some('"'),
                '\'' => Some('\''),
                '`' => Some('`'),
                _ => None,
            };
            if let Some(closer) = closer
                && !self.selection.is_empty()
            {
                return surround_selection(self, *opener, closer);
            }
        }

        match key {
            // --- Opening brackets: insert pair, cursor strictly inside -------
            KeyInput::Char('(') if should_close_bracket(next_char) => Some(vec![
                EditorCommand::InsertText("()".to_string()),
                EditorCommand::MoveCursor(meow_core::MoveDirection::Left, 1),
            ]),
            KeyInput::Char('[') if should_close_bracket(next_char) => Some(vec![
                EditorCommand::InsertText("[]".to_string()),
                EditorCommand::MoveCursor(meow_core::MoveDirection::Left, 1),
            ]),
            KeyInput::Char('{') if should_close_bracket(next_char) => Some(vec![
                EditorCommand::InsertText("{}".to_string()),
                EditorCommand::MoveCursor(meow_core::MoveDirection::Left, 1),
            ]),
            // --- Opening quotes: insert pair, cursor strictly inside ---------
            KeyInput::Char('"')
                if should_close_quote('"', prev_char, next_char, &line_before_cursor) =>
            {
                Some(vec![
                    EditorCommand::InsertText("\"\"".to_string()),
                    EditorCommand::MoveCursor(meow_core::MoveDirection::Left, 1),
                ])
            }
            KeyInput::Char('\'')
                if should_close_quote('\'', prev_char, next_char, &line_before_cursor) =>
            {
                Some(vec![
                    EditorCommand::InsertText("''".to_string()),
                    EditorCommand::MoveCursor(meow_core::MoveDirection::Left, 1),
                ])
            }
            KeyInput::Char('`')
                if should_close_quote('`', prev_char, next_char, &line_before_cursor) =>
            {
                Some(vec![
                    EditorCommand::InsertText("``".to_string()),
                    EditorCommand::MoveCursor(meow_core::MoveDirection::Left, 1),
                ])
            }
            // Electric dedent: typing a closing delimiter on a whitespace-only
            // line dedents one level before inserting the closer.
            KeyInput::Char(c)
                if matches!(c, '}' | ']' | ')')
                    && !line_before_cursor.is_empty()
                    && line_before_cursor.chars().all(|ch| ch == ' ') =>
            {
                let width = meow_core::language_rules::language_rules(language)
                    .indent_width()
                    .max(1);
                let mut cmds: Vec<EditorCommand> =
                    (0..width).map(|_| EditorCommand::DeleteBackward).collect();
                cmds.push(EditorCommand::InsertText(c.to_string()));
                Some(cmds)
            }
            // Tab: insert the language's indent unit (one tab, or `width`
            // spaces).
            KeyInput::Tab => {
                let add = match language_rules(language).indent {
                    IndentUnit::Tabs(_) => "\t".to_string(),
                    IndentUnit::Spaces(w) => " ".repeat(w),
                };
                Some(vec![EditorCommand::InsertText(add)])
            }

            // --- Smart Enter: empty bracket pair expansion, doc-comment and
            // Markdown list continuation, or fall through to default
            // auto-indent (inherits leading whitespace, +1 level on openers).
            KeyInput::Enter => {
                if let Some(cmds) = meow_core::enter_rules::smart_enter(
                    language, line, col, prev_char, next_char, &line_str,
                ) {
                    return Some(cmds);
                }
                None
            }

            // --- Backspace: delete an empty pair atomically -----------------
            KeyInput::Backspace => {
                let is_empty_pair = matches!(
                    (prev_char, next_char),
                    (Some('('), Some(')'))
                        | (Some('['), Some(']'))
                        | (Some('{'), Some('}'))
                        | (Some('"'), Some('"'))
                        | (Some('\''), Some('\''))
                        | (Some('`'), Some('`'))
                );
                if is_empty_pair {
                    // DeleteBackward removes the opening char; DeleteForward
                    // removes the closing char now under the cursor.
                    Some(vec![
                        EditorCommand::DeleteBackward,
                        EditorCommand::DeleteForward,
                    ])
                } else if !line_before_cursor.is_empty()
                    && line_before_cursor.chars().all(|ch| ch == ' ')
                {
                    // Soft-tab backspace: delete back to the previous tab stop.
                    let n = meow_core::enter_rules::soft_tab_backspace_cols(col, language);
                    let cmds: Vec<EditorCommand> =
                        (0..n).map(|_| EditorCommand::DeleteBackward).collect();
                    Some(cmds)
                } else {
                    None
                }
            }

            _ => None,
        }
    }
}

/// True when an opening bracket should auto-close before `next`.
///
/// Brackets close before whitespace, any closing delimiter, punctuation, or
/// end-of-line, but *never* before an alphanumeric character or `_` (so you
/// can wrap `foo` by typing `(` before it, getting `(foo` not `()foo`).
fn should_close_bracket(next: Option<char>) -> bool {
    match next {
        None => true, // end of line
        Some(c) => !(c.is_alphanumeric() || c == '_'),
    }
}

/// True when an opening quote should auto-close.
///
/// Quotes close before whitespace, punctuation, closing delimiters, or
/// end-of-line, but never before an alphanumeric character or `_`, never after
/// an unescaped backslash, and never when the line already has an odd number of
/// unescaped quotes of that type (we are already inside a string).
fn should_close_quote(
    quote: char,
    prev: Option<char>,
    next: Option<char>,
    line_before_cursor: &str,
) -> bool {
    // Never close before an alphanumeric character or `_`.
    if next.is_some_and(|c| c.is_alphanumeric() || c == '_') {
        return false;
    }
    // `'` never closes after alphanumeric, `_`, `&`, or `<` (Rust lifetimes
    // like `&'static`, `Foo<'a>`, and English contractions like `don't`).
    if quote == '\''
        && prev.is_some_and(|p| p.is_alphanumeric() || p == '_' || p == '&' || p == '<')
    {
        return false;
    }
    // Never close after an unescaped backslash (e.g. `\"`).
    if prev == Some('\\') {
        return false;
    }
    // Don't open a new quote when we are already inside one on this line.
    if unescaped_quote_count_before(line_before_cursor, quote) % 2 == 1 {
        return false;
    }
    true
}

/// Count `quote` occurrences in `s` that are not escaped by a backslash.
fn unescaped_quote_count_before(s: &str, quote: char) -> usize {
    let mut count = 0usize;
    let mut escaped = false;
    for ch in s.chars() {
        if escaped {
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == quote {
            count += 1;
        }
    }
    count
}

/// Wrap the active selection in `opener` … `closer` as a single undoable edit,
/// leaving the cursor between the selected text and the closer (e.g. `abc`
/// selected, typing `(` → `(abc|)`).
///
/// Returns `Some(vec![])` to signal the keystroke was fully handled (no
/// `EditorCommand`s needed since the buffer is mutated directly).
fn surround_selection(
    sess: &mut EditorSession,
    opener: char,
    closer: char,
) -> Option<Vec<EditorCommand>> {
    let buf = sess.workspace.active_buffer_mut()?;
    let sel = sess.selection;
    if sel.is_empty() {
        return None;
    }
    let start = buf.pos_to_char_inclusive(sel.start());
    let end = buf.pos_to_char_inclusive(sel.end());
    let selected = buf
        .rope
        .get_slice(start..end)
        .map(|s| s.to_string())
        .unwrap_or_default();
    let wrapped = format!("{opener}{selected}{closer}");
    buf.begin_transaction();
    buf.replace_range(start, end, &wrapped);
    // Place the cursor between the selected text and the closer.
    let cursor_char = start + 1 + selected.chars().count();
    buf.set_cursor_position(buf.char_to_pos(cursor_char));
    buf.commit_transaction();
    sess.selection = Selection::caret(buf.cursor_position());
    Some(vec![])
}
