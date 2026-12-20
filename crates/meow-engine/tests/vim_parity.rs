use meow_core::{EditorCommand, KeyInput, Mode, MoveDirection, Position, Selection};
use meow_engine::vim::{Operator, PendingKey, VimEngine};
use meow_engine::workspace::Workspace;

fn insert(ws: &mut Workspace, text: &str) {
    ws.active_buffer_mut()
        .unwrap()
        .insert_str(Position::origin(), text);
}

fn set_cursor(ws: &mut Workspace, pos: Position) {
    ws.active_buffer_mut().unwrap().set_cursor_position(pos);
}

fn line(ws: &Workspace) -> String {
    ws.active_buffer().unwrap().line_str(0).unwrap_or_default()
}

fn run_cmds(ws: &mut Workspace, vim: &mut VimEngine, cmds: Vec<EditorCommand>) {
    let mut sel = Selection::caret(Position::origin());
    for cmd in cmds {
        ws.apply_command(vim, &mut sel, cmd);
    }
}

#[test]
fn insert_a_end_of_line_then_bs_deletes_last_char() {
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    insert(&mut ws, "abc");
    let mut vim = VimEngine::new();

    // A -> insert at line end (col == 3 == line_len).
    let cmds = vim.process_key(KeyInput::Char('A'));
    assert!(vim.mode == Mode::Insert);
    assert!(
        cmds.iter()
            .any(|c| matches!(c, EditorCommand::MoveCursor(MoveDirection::LineEnd, 1)))
    );
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(
        ws.active_buffer().unwrap().cursor_position(),
        Position { line: 0, col: 3 }
    );

    // <BS> deletes the last char.
    let cmds = vim.process_key(KeyInput::Backspace);
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(line(&ws), "ab");
}

#[test]
fn insert_a_on_brace_then_bs_deletes_brace() {
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    insert(&mut ws, "fn foo() {}");
    let mut vim = VimEngine::new();

    let cmds = vim.process_key(KeyInput::Char('A'));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(
        ws.active_buffer().unwrap().cursor_position(),
        Position { line: 0, col: 11 }
    );

    let cmds = vim.process_key(KeyInput::Backspace);
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(line(&ws), "fn foo() {");
}

#[test]
fn exit_insert_clamps_cursor_back_one() {
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    insert(&mut ws, "abc");
    let mut vim = VimEngine::new();

    let cmds = vim.process_key(KeyInput::Char('A'));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(
        ws.active_buffer().unwrap().cursor_position(),
        Position { line: 0, col: 3 }
    );

    let cmds = vim.process_key(KeyInput::Esc);
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(vim.mode, Mode::Normal);
    assert_eq!(
        ws.active_buffer().unwrap().cursor_position(),
        Position { line: 0, col: 2 }
    );
}

#[test]
fn find_t_semicolon_comma_move_accurately() {
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    insert(&mut ws, "foo(bar)");
    set_cursor(&mut ws, Position { line: 0, col: 0 });
    let mut vim = VimEngine::new();

    let _cmds = vim.process_key(KeyInput::Char('f'));
    assert_eq!(
        vim.pending,
        PendingKey::Find {
            forward: true,
            till: false,
            operator: None,
        }
    );
    let cmds = vim.process_key(KeyInput::Char(')'));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(
        ws.active_buffer().unwrap().cursor_position(),
        Position { line: 0, col: 7 }
    );

    let cmds = vim.process_key(KeyInput::Char(';'));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(
        ws.active_buffer().unwrap().cursor_position(),
        Position { line: 0, col: 7 }
    );

    set_cursor(&mut ws, Position { line: 0, col: 0 });
    let _cmds = vim.process_key(KeyInput::Char('t'));
    assert_eq!(
        vim.pending,
        PendingKey::Find {
            forward: true,
            till: true,
            operator: None,
        }
    );
    let cmds = vim.process_key(KeyInput::Char('('));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(
        ws.active_buffer().unwrap().cursor_position(),
        Position { line: 0, col: 2 }
    );

    set_cursor(&mut ws, Position { line: 0, col: 7 });
    let _cmds = vim.process_key(KeyInput::Char(','));
    let cmds = vim.process_key(KeyInput::Char(')'));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(
        ws.active_buffer().unwrap().cursor_position(),
        Position { line: 0, col: 7 }
    );
}

#[test]
fn find_with_count() {
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    insert(&mut ws, "a.b.c.d");
    set_cursor(&mut ws, Position { line: 0, col: 0 });
    let mut vim = VimEngine::new();

    let _cmds = vim.process_key(KeyInput::Char('2'));
    assert_eq!(vim.count, Some(2));
    let _cmds = vim.process_key(KeyInput::Char('f'));
    let cmds = vim.process_key(KeyInput::Char('.'));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(
        ws.active_buffer().unwrap().cursor_position(),
        Position { line: 0, col: 3 }
    );
}

#[test]
fn text_objects_ci_di_da_yiw_dip() {
    // ci" changes inside quotes.
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    insert(&mut ws, "let x = \"hello\";");
    set_cursor(&mut ws, Position { line: 0, col: 10 });
    let mut vim = VimEngine::new();

    let _cmds = vim.process_key(KeyInput::Char('c'));
    let _cmds = vim.process_key(KeyInput::Char('i'));
    let cmds = vim.process_key(KeyInput::Char('"'));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(line(&ws), "let x = \"\";");
    assert_eq!(vim.mode, Mode::Insert);

    // di{ deletes inside braces.
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    insert(&mut ws, "fn f() { body }");
    set_cursor(&mut ws, Position { line: 0, col: 10 });
    let mut vim = VimEngine::new();

    let _cmds = vim.process_key(KeyInput::Char('d'));
    let _cmds = vim.process_key(KeyInput::Char('i'));
    let cmds = vim.process_key(KeyInput::Char('{'));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(line(&ws), "fn f() {}");

    // da( deletes parentheses including parens.
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    insert(&mut ws, "foo(bar)");
    set_cursor(&mut ws, Position { line: 0, col: 4 });
    let mut vim = VimEngine::new();

    let _cmds = vim.process_key(KeyInput::Char('d'));
    let _cmds = vim.process_key(KeyInput::Char('a'));
    let cmds = vim.process_key(KeyInput::Char('('));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(line(&ws), "foo");

    // yiw yanks inner word.
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    insert(&mut ws, "hello world");
    set_cursor(&mut ws, Position { line: 0, col: 0 });
    let mut vim = VimEngine::new();

    let _cmds = vim.process_key(KeyInput::Char('y'));
    let _cmds = vim.process_key(KeyInput::Char('i'));
    let cmds = vim.process_key(KeyInput::Char('w'));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(vim.register.text, "hello");
}

#[test]
fn cw_equals_ce() {
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    insert(&mut ws, "hello world");
    set_cursor(&mut ws, Position { line: 0, col: 0 });
    let mut vim = VimEngine::new();

    let _cmds = vim.process_key(KeyInput::Char('c'));
    assert_eq!(vim.operator, Some(Operator::Change));
    let cmds = vim.process_key(KeyInput::Char('w'));
    assert!(
        cmds.iter()
            .any(|c| matches!(c, EditorCommand::ChangeMotion(MoveDirection::WordEnd, _)))
    );
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(vim.mode, Mode::Insert);
    assert_eq!(line(&ws), " world");
}

#[test]
fn gcc_toggles_comment() {
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    insert(&mut ws, "// hello world");
    ws.active_buffer_mut().unwrap().language = meow_core::Language::Rust;
    let mut vim = VimEngine::new();

    let _cmds = vim.process_key(KeyInput::Char('g'));
    assert_eq!(vim.pending, PendingKey::G);
    let _cmds = vim.process_key(KeyInput::Char('c'));
    assert_eq!(vim.pending, PendingKey::Comment);
    let cmds = vim.process_key(KeyInput::Char('c'));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(line(&ws), "hello world");

    let _cmds = vim.process_key(KeyInput::Char('g'));
    let _cmds = vim.process_key(KeyInput::Char('c'));
    let cmds = vim.process_key(KeyInput::Char('c'));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(line(&ws), "// hello world");
}

#[test]
fn ctrl_a_ctrl_x_increment_decrement() {
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    insert(&mut ws, "value = 42");
    set_cursor(&mut ws, Position { line: 0, col: 8 });
    let mut vim = VimEngine::new();

    let cmds = vim.process_key(KeyInput::Ctrl('a'));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(line(&ws), "value = 43");

    // Move back onto the number, then decrement.
    set_cursor(&mut ws, Position { line: 0, col: 8 });
    let cmds = vim.process_key(KeyInput::Ctrl('x'));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(line(&ws), "value = 42");
}

#[test]
fn macro_record_and_replay() {
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    insert(&mut ws, "hello world");
    set_cursor(&mut ws, Position { line: 0, col: 0 });
    let mut vim = VimEngine::new();

    // Record `dw` into register 'a' (both keys are Normal-mode keys).
    let _cmds = vim.process_key(KeyInput::Char('q'));
    assert_eq!(vim.pending, PendingKey::MacroRecord(' '));
    let _cmds = vim.process_key(KeyInput::Char('a'));
    assert_eq!(vim.recording_macro, Some('a'));

    // `dw` deletes "hello ".
    let cmds = vim.process_key(KeyInput::Char('d'));
    run_cmds(&mut ws, &mut vim, cmds);
    let cmds = vim.process_key(KeyInput::Char('w'));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(line(&ws), "world");

    let _cmds = vim.process_key(KeyInput::Char('q'));
    assert_eq!(vim.recording_macro, None);
    assert_eq!(vim.last_macro, Some('a'));

    // Replay on a fresh buffer: `@@` repeats the last macro (`dw`).
    let mut ws2 = Workspace::new();
    ws2.buffers.push(meow_core::Buffer::empty());
    insert(&mut ws2, "hello world");
    set_cursor(&mut ws2, Position { line: 0, col: 0 });
    let _cmds = vim.process_key(KeyInput::Char('@'));
    let cmds = vim.process_key(KeyInput::Char('@'));
    run_cmds(&mut ws2, &mut vim, cmds);
    assert_eq!(line(&ws2), "world");
}

#[test]
fn marks_set_and_jump() {
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    insert(&mut ws, "line one\nline two");
    let mut vim = VimEngine::new();

    set_cursor(&mut ws, Position { line: 0, col: 3 });
    let _cmds = vim.process_key(KeyInput::Char('m'));
    assert_eq!(vim.pending, PendingKey::MarkSet);
    let cmds = vim.process_key(KeyInput::Char('a'));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(vim.marks.get(&'a'), Some(&Position { line: 0, col: 3 }));

    set_cursor(&mut ws, Position { line: 1, col: 0 });
    let _cmds = vim.process_key(KeyInput::Char('`'));
    assert_eq!(vim.pending, PendingKey::MarkJump);
    let cmds = vim.process_key(KeyInput::Char('a'));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(
        ws.active_buffer().unwrap().cursor_position(),
        Position { line: 0, col: 3 }
    );
}

#[test]
fn named_register_yank_and_put() {
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    insert(&mut ws, "hello world");
    let mut vim = VimEngine::new();

    let _cmds = vim.process_key(KeyInput::Char('"'));
    assert_eq!(vim.pending, PendingKey::Register);
    let _cmds = vim.process_key(KeyInput::Char('a'));
    assert_eq!(vim.pending_register, Some('a'));
    let _cmds = vim.process_key(KeyInput::Char('y'));
    let cmds = vim.process_key(KeyInput::Char('y'));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(vim.registers.named.get(&'a').unwrap().text, "hello world");

    // "ap pastes linewise on a new line below.
    let _cmds = vim.process_key(KeyInput::Char('"'));
    let _cmds = vim.process_key(KeyInput::Char('a'));
    let cmds = vim.process_key(KeyInput::Char('p'));
    run_cmds(&mut ws, &mut vim, cmds);
    let buf = ws.active_buffer().unwrap();
    assert_eq!(buf.line_count(), 2);
    assert_eq!(buf.line_str(0).unwrap(), "hello world");
    assert_eq!(buf.line_str(1).unwrap(), "hello world");
}

#[test]
fn substitute_global_replaces_all() {
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    insert(&mut ws, "foo foo\nfoo bar");
    let mut vim = VimEngine::new();

    // :%s/foo/bar/g via command mode.
    let _cmds = vim.process_key(KeyInput::Char(':'));
    assert_eq!(vim.mode, Mode::Command);
    for ch in "%s/foo/bar/g".chars() {
        let cmds = vim.process_key(KeyInput::Char(ch));
        run_cmds(&mut ws, &mut vim, cmds);
    }
    let cmds = vim.process_key(KeyInput::Enter);
    run_cmds(&mut ws, &mut vim, cmds);
    // After Enter, substitute applied.
    let buf = ws.active_buffer().unwrap();
    assert_eq!(buf.line_str(0).unwrap(), "bar bar");
    assert_eq!(buf.line_str(1).unwrap(), "bar bar");
}

#[test]
fn dot_repeat_last_edit() {
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    insert(&mut ws, "hello world");
    set_cursor(&mut ws, Position { line: 0, col: 0 });
    let mut vim = VimEngine::new();

    let _cmds = vim.process_key(KeyInput::Char('d'));
    let cmds = vim.process_key(KeyInput::Char('w'));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(line(&ws), "world");

    let cmds = vim.process_key(KeyInput::Char('.'));
    run_cmds(&mut ws, &mut vim, cmds);
    assert_eq!(line(&ws), "");
}

#[test]
fn visual_selection_and_delete() {
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    insert(&mut ws, "hello world");
    let mut vim = VimEngine::new();

    let _cmds = vim.process_key(KeyInput::Char('v'));
    assert_eq!(vim.mode, Mode::Visual);
    // `d` in visual mode produces DeleteSelection.
    let cmds = vim.process_key(KeyInput::Char('d'));
    assert!(
        cmds.iter()
            .any(|c| matches!(c, EditorCommand::DeleteSelection))
    );
    assert_eq!(vim.mode, Mode::Normal);
}
