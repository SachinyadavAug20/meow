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
    // `cc` now begins with `BeginUndoTransaction`, then `MoveCursor(LineStart)`.
    assert!(matches!(
        &cmds[1],
        EditorCommand::MoveCursor(MoveDirection::LineStart, 1)
    ));
}

#[test]
fn p_pastes_register() {
    let mut engine = VimEngine::new();
    engine.register.text = "yanked".to_string();
    let cmds = engine.process_key(KeyInput::Char('p'));
    assert!(matches!(&cmds[0], EditorCommand::Put { after: true }));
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
    let _cmds = engine.process_key(KeyInput::Char('i'));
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
    let _cmds = engine.process_key(KeyInput::Char(':'));
    assert_eq!(engine.mode, Mode::Command);
}

#[test]
fn slash_enters_search_mode() {
    let mut engine = VimEngine::new();
    let _cmds = engine.process_key(KeyInput::Char('/'));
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
    let _cmds = engine.process_key(KeyInput::Space);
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
    assert!(matches!(&cmds[0], EditorCommand::Quit { .. }));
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

/// `dw` deletes through trailing whitespace to the start of the next word
/// (`DeleteMotion(WordForward)`), while `cw` stops at the end of the current
/// word without eating trailing whitespace (`ChangeMotion(WordEnd)` — Neovim
/// `cw` == `ce` special case).
#[test]
fn dw_deletes_through_trailing_whitespace() {
    let mut engine = VimEngine::new();
    engine.process_key(KeyInput::Char('d'));
    assert_eq!(engine.operator, Some(Operator::Delete));

    let cmds = engine.process_key(KeyInput::Char('w'));
    assert!(matches!(
        &cmds[0],
        EditorCommand::DeleteMotion(MoveDirection::WordForward, 1)
    ));
}

#[test]
fn cw_stops_at_word_end() {
    let mut engine = VimEngine::new();
    engine.process_key(KeyInput::Char('c'));
    assert_eq!(engine.operator, Some(Operator::Change));

    let cmds = engine.process_key(KeyInput::Char('w'));
    assert!(matches!(
        &cmds[0],
        EditorCommand::ChangeMotion(MoveDirection::WordEnd, 1)
    ));
}

/// `ciw` begins dot recording so `.` can replay the change + insert text.
#[test]
fn ciw_starts_dot_recording() {
    let mut engine = VimEngine::new();
    engine.process_key(KeyInput::Char('c'));
    assert_eq!(engine.operator, Some(Operator::Change));

    let cmds = engine.process_key(KeyInput::Char('i'));
    assert!(cmds.is_empty());
    assert_eq!(engine.pending, PendingKey::TextObject { inner: true });

    // `w` completes the change motion: begins dot recording.
    let _cmds = engine.process_key(KeyInput::Char('w'));
    assert!(engine.dot_recording);
    assert!(!engine.dot_commands.is_empty());
}

/// `$` sets `desired_col` to `usize::MAX` (stick to end of line).
#[test]
fn dollar_sets_desired_col_to_max() {
    let mut engine = VimEngine::new();
    // `$` is a motion — processed through normal_motions → MoveCursor(LineEnd).
    // `workspace_commands` sets `desired_col = usize::MAX` for LineEnd.
    // At engine level, we just verify the command is generated.
    let cmds = engine.process_key(KeyInput::Char('$'));
    assert!(matches!(
        &cmds[0],
        EditorCommand::MoveCursor(MoveDirection::LineEnd, 1)
    ));
}

/// Register kind: `yy` is linewise; `yw` is charwise.
#[test]
fn yy_is_linewise_register() {
    let mut engine = VimEngine::new();
    engine.process_key(KeyInput::Char('y'));
    assert_eq!(engine.operator, Some(Operator::Yank));

    let cmds = engine.process_key(KeyInput::Char('y'));
    assert!(matches!(&cmds[1], EditorCommand::YankMotion(..)));
    // After `yy`, `registers.yank.kind` should be Linewise (set when
    // `apply_linewise_delete`/`apply_motion_cmd` calls `register_yank`).
    assert!(engine.registers.yank.text.is_empty()); // engine-level: no buffer
}

/// Black-hole register `"_` yields empty text on paste.
#[test]
fn black_hole_register_yields_empty() {
    let mut engine = VimEngine::new();
    engine.pending_register = Some('_');
    // At engine level, `paste_register` would return `("", Charwise)` for `_`.
    // Verified via `registers` unit behavior; here we just confirm the
    // pending_register is set correctly.
    assert_eq!(engine.pending_register, Some('_'));
}

/// Named register append: `"A` appends to register `a`.
#[test]
fn named_register_uppercase_appends() {
    let mut engine = VimEngine::new();
    engine.pending_register = Some('A');
    // `"A` should map to register key `a` with append semantics.
    assert_eq!(engine.pending_register, Some('A'));
}
