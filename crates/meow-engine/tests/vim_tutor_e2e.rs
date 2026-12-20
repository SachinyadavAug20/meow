use meow_core::{KeyInput, Language, Position};
use meow_engine::{EditorSession, workspace::Workspace};

/// Helper: type a sequence of keys into the session.
/// Supports `<Esc>`, `<CR>`, `<C-x>` notation mixed with plain chars.
fn type_keys(session: &mut EditorSession, keys: &str) {
    let mut chars = keys.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '<' {
            let mut key = String::new();
            key.push(ch);
            while let Some(&c) = chars.peek() {
                key.push(c);
                chars.next();
                if c == '>' {
                    break;
                }
            }
            match key.as_str() {
                "<Esc>" => {
                    session.handle_key(KeyInput::Esc);
                }
                "<CR>" => {
                    session.handle_key(KeyInput::Enter);
                }
                "<Tab>" => {
                    session.handle_key(KeyInput::Tab);
                }
                "<BS>" => {
                    session.handle_key(KeyInput::Backspace);
                }
                "<Del>" => {
                    session.handle_key(KeyInput::Delete);
                }
                "<Up>" => {
                    session.handle_key(KeyInput::Up);
                }
                "<Down>" => {
                    session.handle_key(KeyInput::Down);
                }
                "<Left>" => {
                    session.handle_key(KeyInput::Left);
                }
                "<Right>" => {
                    session.handle_key(KeyInput::Right);
                }
                "<Home>" => {
                    session.handle_key(KeyInput::Home);
                }
                "<End>" => {
                    session.handle_key(KeyInput::End);
                }
                "<PageUp>" => {
                    session.handle_key(KeyInput::PageUp);
                }
                "<PageDown>" => {
                    session.handle_key(KeyInput::PageDown);
                }
                "<Space>" => {
                    session.handle_key(KeyInput::Space);
                }
                s if s.starts_with("<C-") && s.ends_with('>') => {
                    let c = s[3..s.len() - 1].chars().next().unwrap_or(' ');
                    session.handle_key(KeyInput::Ctrl(c));
                }
                _ => {}
            }
        } else {
            session.handle_key(KeyInput::Char(ch));
        }
    }
}

/// Helper: get the active buffer's full text as a vector of lines.
fn buf_lines(ws: &Workspace) -> Vec<String> {
    let buf = ws.active_buffer().unwrap();
    (0..buf.line_count())
        .map(|i| buf.line_str(i).unwrap_or_default())
        .collect()
}

/// Helper: get the active buffer's cursor position.
fn cursor(ws: &Workspace) -> Position {
    ws.active_buffer().unwrap().cursor_position()
}

/// Helper: create a session with text and cursor at (0, 0).
fn session_with_text(text: &str) -> EditorSession {
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    let buf = ws.active_buffer_mut().unwrap();
    buf.insert_str(Position::origin(), text);
    buf.set_cursor_position(Position::origin());
    EditorSession::new(ws)
}

mod lesson1 {
    use super::*;

    #[test]
    fn movement_and_basic_edit() {
        let mut session = session_with_text("hello");
        // x deletes char under cursor (h), l moves right
        type_keys(&mut session, "xl");
        assert_eq!(buf_lines(&session.workspace), ["ello"]);
    }
}

mod lesson2 {
    use super::*;

    #[test]
    fn operators_motions_counts_undo() {
        let mut session = session_with_text("one two three\nfour five");
        // dw deletes "one "
        type_keys(&mut session, "dw");
        assert_eq!(buf_lines(&session.workspace), ["two three", "four five"]);

        // dd deletes the current line
        type_keys(&mut session, "dd");
        assert_eq!(buf_lines(&session.workspace), ["four five"]);

        // u undoes
        type_keys(&mut session, "u");
        assert_eq!(buf_lines(&session.workspace), ["two three", "four five"]);

        // Ctrl-r redoes
        type_keys(&mut session, "<C-r>");
        assert_eq!(buf_lines(&session.workspace), ["four five"]);
    }

    #[test]
    fn dd_deletes_line() {
        let mut session = session_with_text("line1\nline2\nline3");
        type_keys(&mut session, "dd");
        assert_eq!(buf_lines(&session.workspace), ["line2", "line3"]);
    }

    #[test]
    fn dj_deletes_two_lines_linewise() {
        // d2j = delete current line + 2 lines below = 3 lines total, linewise
        let mut session = session_with_text("a\nb\nc\nd");
        type_keys(&mut session, "d2j");
        assert_eq!(buf_lines(&session.workspace), ["d"]);
    }
}

mod lesson3 {
    use super::*;

    #[test]
    fn put_and_change() {
        let mut session = session_with_text("hello world");
        // cw changes "hello" to nothing (change to end of word)
        type_keys(&mut session, "cw");
        type_keys(&mut session, "goodbye");
        type_keys(&mut session, "<Esc>");
        assert_eq!(buf_lines(&session.workspace), ["goodbye world"]);

        // yy then p (linewise put below)
        type_keys(&mut session, "yy");
        type_keys(&mut session, "p");
        assert_eq!(
            buf_lines(&session.workspace),
            ["goodbye world", "goodbye world"]
        );
    }

    #[test]
    fn dd_then_p_swaps_lines() {
        let mut session = session_with_text("first\nsecond");
        type_keys(&mut session, "dd");
        assert_eq!(buf_lines(&session.workspace), ["second"]);
        type_keys(&mut session, "p");
        assert_eq!(buf_lines(&session.workspace), ["second", "first"]);
    }

    #[test]
    fn r_replaces_char() {
        let mut session = session_with_text("hello");
        // rx replaces char under cursor with x
        type_keys(&mut session, "rx");
        assert_eq!(buf_lines(&session.workspace), ["xello"]);
    }

    #[test]
    fn ce_changes_to_end_of_word() {
        let mut session = session_with_text("hello world");
        // ce == cw, change to end of word
        type_keys(&mut session, "ce");
        type_keys(&mut session, "there");
        type_keys(&mut session, "<Esc>");
        assert_eq!(buf_lines(&session.workspace), ["there world"]);
    }
}

mod lesson4 {
    use super::*;

    #[test]
    fn substitute_global() {
        let mut session = session_with_text("foo bar foo baz");
        // :%s/foo/bar/g
        type_keys(&mut session, ":");
        type_keys(&mut session, "%s/foo/bar/g");
        session.handle_key(KeyInput::Enter);
        assert_eq!(buf_lines(&session.workspace), ["bar bar bar baz"]);
    }

    #[test]
    fn zero_goes_to_line_start() {
        let mut session = session_with_text("hello world");
        type_keys(&mut session, "$");
        type_keys(&mut session, "0");
        let pos = cursor(&session.workspace);
        assert_eq!(pos, Position { line: 0, col: 0 });
    }
}

mod advanced {
    use super::*;

    #[test]
    fn macros_record_and_replay() {
        let mut session = session_with_text("hello world");
        // Record qa dw q into register 'a' (dw executes during recording too)
        type_keys(&mut session, "qa");
        type_keys(&mut session, "dw");
        type_keys(&mut session, "q");
        assert_eq!(buf_lines(&session.workspace), ["world"]);

        // Replay @a on the current buffer: dw deletes "world"
        type_keys(&mut session, "0");
        type_keys(&mut session, "@a");
        assert_eq!(buf_lines(&session.workspace), [""]);

        // @@ repeats last macro (dw on empty, no-op)
        type_keys(&mut session, "@@");
        assert_eq!(buf_lines(&session.workspace), [""]);
    }

    #[test]
    fn dot_repeat() {
        let mut session = session_with_text("hello world");
        type_keys(&mut session, "dw");
        assert_eq!(buf_lines(&session.workspace), ["world"]);
        type_keys(&mut session, ".");
        assert_eq!(buf_lines(&session.workspace), [""]);
    }

    #[test]
    fn dot_repeat_insert_text() {
        let mut session = session_with_text("\"bar\"");
        // ci"x<Esc> changes inside quotes to "x"
        type_keys(&mut session, "ci");
        type_keys(&mut session, "\"");
        type_keys(&mut session, "x");
        type_keys(&mut session, "<Esc>");
        assert_eq!(buf_lines(&session.workspace), ["\"x\""]);
        // . repeats the text object change (deletes inside quotes and re-inserts text)
        type_keys(&mut session, ".");
        assert_eq!(buf_lines(&session.workspace), ["\"x\""]);
    }

    #[test]
    fn named_register_yank_put() {
        let mut session = session_with_text("hello world");
        // "ayy yanks line into register a
        type_keys(&mut session, "\"");
        type_keys(&mut session, "a");
        type_keys(&mut session, "yy");
        // "ap puts it after
        type_keys(&mut session, "\"");
        type_keys(&mut session, "a");
        type_keys(&mut session, "p");
        assert_eq!(
            buf_lines(&session.workspace),
            ["hello world", "hello world"]
        );
    }

    #[test]
    fn black_hole_register() {
        let mut session = session_with_text("line1\nline2");
        // "_dd deletes line without clobbering unnamed register
        type_keys(&mut session, "\"");
        type_keys(&mut session, "_");
        type_keys(&mut session, "dd");
        assert_eq!(buf_lines(&session.workspace), ["line2"]);
    }

    #[test]
    fn no_arg_startup_no_panic() {
        // Empty workspace with scratch buffer should not panic
        let mut ws = Workspace::new();
        ws.buffers.push(meow_core::Buffer::empty());
        let mut session = EditorSession::new(ws);
        type_keys(&mut session, "ihello");
        type_keys(&mut session, "<Esc>");
        let buf = session.workspace.active_buffer().unwrap();
        assert_eq!(buf.line_str(0).unwrap(), "hello");
    }

    #[test]
    fn undo_line_u_capital() {
        let mut session = session_with_text("hello world\nfoo bar");
        type_keys(&mut session, "dd");
        assert_eq!(buf_lines(&session.workspace), ["foo bar"]);
        type_keys(&mut session, "u");
        assert_eq!(buf_lines(&session.workspace), ["hello world", "foo bar"]);
    }

    #[test]
    fn visual_line_delete() {
        let mut session = session_with_text("line1\nline2\nline3");
        type_keys(&mut session, "V");
        type_keys(&mut session, "d");
        assert_eq!(buf_lines(&session.workspace), ["line2", "line3"]);
    }

    #[test]
    fn gcc_toggle_comment() {
        let mut session = session_with_text("// hello world");
        session.workspace.active_buffer_mut().unwrap().language = Language::Rust;
        type_keys(&mut session, "gcc");
        assert_eq!(buf_lines(&session.workspace), ["hello world"]);
    }

    #[test]
    fn dd_deletes_last_line_of_multi_line_buffer() {
        let mut session = session_with_text("line1\nline2\nline3");
        type_keys(&mut session, "G"); // DocumentEnd -> last line
        type_keys(&mut session, "0"); // line start
        type_keys(&mut session, "dd");
        assert_eq!(buf_lines(&session.workspace), ["line1", "line2"]);
        let pos = cursor(&session.workspace);
        assert_eq!(pos, Position { line: 1, col: 0 });
    }

    #[test]
    fn dd_deletes_only_line() {
        let mut session = session_with_text("hello");
        type_keys(&mut session, "dd");
        assert_eq!(buf_lines(&session.workspace), [""]);
        let pos = cursor(&session.workspace);
        assert_eq!(pos, Position { line: 0, col: 0 });
    }

    #[test]
    fn dd_undo_restores_last_line() {
        let mut session = session_with_text("line1\nline2\nline3");
        type_keys(&mut session, "G");
        type_keys(&mut session, "0");
        type_keys(&mut session, "dd");
        assert_eq!(buf_lines(&session.workspace), ["line1", "line2"]);
        type_keys(&mut session, "u");
        // Undo restores the exact deleted last line.
        assert_eq!(buf_lines(&session.workspace), ["line1", "line2", "line3"]);
    }

    #[test]
    fn dd_deletes_first_line_still_works() {
        let mut session = session_with_text("line1\nline2\nline3");
        type_keys(&mut session, "dd");
        assert_eq!(buf_lines(&session.workspace), ["line2", "line3"]);
    }

    #[test]
    fn dj_on_last_line_is_noop() {
        let mut session = session_with_text("line1\nline2\nline3");
        type_keys(&mut session, "G");
        type_keys(&mut session, "0");
        type_keys(&mut session, "dj");
        // `dj` on the last line is a no-op in Neovim (motion aborts).
        assert_eq!(buf_lines(&session.workspace), ["line1", "line2", "line3"]);
    }

    #[test]
    fn dk_on_first_line_is_noop() {
        let mut session = session_with_text("line1\nline2\nline3");
        type_keys(&mut session, "dk");
        // `dk` on the first line is a no-op in Neovim (motion aborts).
        assert_eq!(buf_lines(&session.workspace), ["line1", "line2", "line3"]);
    }

    #[test]
    fn visual_line_delete_last_line() {
        let mut session = session_with_text("line1\nline2\nline3");
        type_keys(&mut session, "G");
        type_keys(&mut session, "0");
        type_keys(&mut session, "V");
        type_keys(&mut session, "d");
        assert_eq!(buf_lines(&session.workspace), ["line1", "line2"]);
    }
}

mod buffers {
    use super::*;

    #[test]
    fn buffer_switching() {
        let mut ws = Workspace::new();
        ws.buffers.push(meow_core::Buffer::empty());
        ws.buffers.push(meow_core::Buffer::empty());
        ws.active_buffer_mut()
            .unwrap()
            .insert_str(Position::origin(), "buf1");
        ws.buffers
            .get_mut(1)
            .unwrap()
            .insert_str(Position::origin(), "buf2");
        ws.active_buffer_mut()
            .unwrap()
            .set_cursor_position(Position::origin());
        let mut session = EditorSession::new(ws);
        type_keys(&mut session, ":bn");
        session.handle_key(KeyInput::Enter);
        assert_eq!(
            session
                .workspace
                .active_buffer()
                .unwrap()
                .line_str(0)
                .unwrap(),
            "buf2"
        );
    }
}
