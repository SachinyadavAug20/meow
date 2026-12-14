use meow_core::{EditorCommand, KeyInput, Mode, MoveDirection};
use meow_engine::vim::{Operator, PendingKey, VimEngine};

#[test]
fn hjkl_motions_move_cursor() {
    let mut engine = VimEngine::new();

    let cmds = engine.process_key(KeyInput::Char('j'));
    assert!(matches!(
        &cmds[0],
        EditorCommand::MoveCursor(MoveDirection::Down, 1)
    ));

    let cmds = engine.process_key(KeyInput::Char('k'));
    assert!(matches!(
        &cmds[0],
        EditorCommand::MoveCursor(MoveDirection::Up, 1)
    ));

    let cmds = engine.process_key(KeyInput::Char('h'));
    assert!(matches!(
        &cmds[0],
        EditorCommand::MoveCursor(MoveDirection::Left, 1)
    ));

    let cmds = engine.process_key(KeyInput::Char('l'));
    assert!(matches!(
        &cmds[0],
        EditorCommand::MoveCursor(MoveDirection::Right, 1)
    ));
}

#[test]
fn count_prefix_works() {
    let mut engine = VimEngine::new();
    let cmds = engine.process_key(KeyInput::Char('5'));
    assert!(cmds.is_empty());
    assert_eq!(engine.count, Some(5));

    let cmds = engine.process_key(KeyInput::Char('j'));
    assert!(matches!(
        &cmds[0],
        EditorCommand::MoveCursor(MoveDirection::Down, 5)
    ));
}

#[test]
fn gg_goes_to_document_start() {
    let mut engine = VimEngine::new();
    let cmds = engine.process_key(KeyInput::Char('g'));
    assert!(cmds.is_empty());
    assert_eq!(engine.pending, PendingKey::G);

    let cmds = engine.process_key(KeyInput::Char('g'));
    assert!(matches!(
        &cmds[0],
        EditorCommand::MoveCursor(MoveDirection::DocumentStart, 1)
    ));
}

#[test]
fn dw_deletes_word() {
    let mut engine = VimEngine::new();
    let cmds = engine.process_key(KeyInput::Char('d'));
    assert!(cmds.is_empty());
    assert_eq!(engine.operator, Some(Operator::Delete));

    let cmds = engine.process_key(KeyInput::Char('w'));
    assert!(matches!(
        &cmds[0],
        EditorCommand::DeleteMotion(MoveDirection::WordForward, 1)
    ));
}

#[test]
fn yy_yanks_line() {
    let mut engine = VimEngine::new();
    let cmds = engine.process_key(KeyInput::Char('y'));
    assert!(cmds.is_empty());
    assert_eq!(engine.operator, Some(Operator::Yank));

    let cmds = engine.process_key(KeyInput::Char('y'));
    // `yy` moves to line start, then yanks to line end.
    assert!(matches!(
        &cmds[0],
        EditorCommand::MoveCursor(MoveDirection::LineStart, 1)
    ));
    assert!(matches!(
        &cmds[1],
        EditorCommand::YankMotion(MoveDirection::LineEnd, 1)
    ));
}

#[test]
fn cc_changes_line() {
    let mut engine = VimEngine::new();
    let cmds = engine.process_key(KeyInput::Char('c'));
    assert!(cmds.is_empty());
    assert_eq!(engine.operator, Some(Operator::Change));

    let cmds = engine.process_key(KeyInput::Char('c'));
    assert!(matches!(
        &cmds[0],
        EditorCommand::MoveCursor(MoveDirection::LineStart, 1)
    ));
}

#[test]
fn p_pastes_register() {
    let mut engine = VimEngine::new();
    engine.register.text = "yanked".to_string();
    let cmds = engine.process_key(KeyInput::Char('p'));
    assert!(matches!(&cmds[0], EditorCommand::InsertText(t) if t == "yanked"));
}

#[test]
fn u_undoes_ctrl_r_redoes() {
    let mut engine = VimEngine::new();
    let cmds = engine.process_key(KeyInput::Char('u'));
    assert!(matches!(&cmds[0], EditorCommand::Undo));

    let cmds = engine.process_key(KeyInput::Ctrl('r'));
    assert!(matches!(&cmds[0], EditorCommand::Redo));
}

#[test]
fn esc_returns_to_normal() {
    let mut engine = VimEngine::new();
    let cmds = engine.process_key(KeyInput::Char('i'));
    assert_eq!(engine.mode, Mode::Insert);

    let cmds = engine.process_key(KeyInput::Esc);
    // `Esc` emits a `SetMode(Normal)` command; the cursor clamp is applied
    // when the command is executed (see `exit_insert_clamps_cursor_back_one`).
    assert!(
        cmds.iter()
            .any(|c| matches!(c, EditorCommand::SetMode(Mode::Normal)))
    );
}

#[test]
fn colon_enters_command_mode() {
    let mut engine = VimEngine::new();
    let cmds = engine.process_key(KeyInput::Char(':'));
    assert_eq!(engine.mode, Mode::Command);
}

#[test]
fn slash_enters_search_mode() {
    let mut engine = VimEngine::new();
    let cmds = engine.process_key(KeyInput::Char('/'));
    assert_eq!(engine.mode, Mode::Search { forward: true });
}

#[test]
fn visual_mode_d_extends_and_deletes() {
    let mut engine = VimEngine::new();
    engine.process_key(KeyInput::Char('v'));
    assert_eq!(engine.mode, Mode::Visual);

    let cmds = engine.process_key(KeyInput::Char('d'));
    assert!(matches!(&cmds[0], EditorCommand::DeleteSelection));
    assert_eq!(engine.mode, Mode::Normal);
}

#[test]
fn leader_space_e_opens_file_explorer() {
    let mut engine = VimEngine::new();
    let cmds = engine.process_key(KeyInput::Space);
    assert_eq!(engine.pending, PendingKey::Leader);

    let cmds = engine.process_key(KeyInput::Char('e'));
    assert!(matches!(
        &cmds[0],
        EditorCommand::SetMode(Mode::FileExplorer)
    ));
}

#[test]
fn command_mode_q_quits() {
    let mut engine = VimEngine::new();
    engine.mode = Mode::Command;
    engine.command_buf = "q".to_string();
    let cmds = engine.process_key(KeyInput::Enter);
    assert!(matches!(&cmds[0], EditorCommand::Quit));
}

#[test]
fn command_mode_w_saves() {
    let mut engine = VimEngine::new();
    engine.mode = Mode::Command;
    engine.command_buf = "w".to_string();
    let cmds = engine.process_key(KeyInput::Enter);
    assert!(matches!(&cmds[0], EditorCommand::SaveBuffer));
}

#[test]
fn pending_display_shows_sequence() {
    let mut engine = VimEngine::new();
    engine.process_key(KeyInput::Char('g'));
    assert_eq!(engine.pending_display(), Some("g".to_string()));
}
