use meow_core::{Buffer, MoveDirection, Position};

fn test_buffer() -> Buffer {
    let mut buf = Buffer::empty();
    buf.insert_str(Position::origin(), "hello world\nsecond line\nthird");
    buf
}

#[test]
fn move_left_within_line() {
    let buf = test_buffer();
    let pos = Position { line: 0, col: 5 };
    let new_pos = buf.move_cursor(pos, MoveDirection::Left);
    assert_eq!(new_pos, Position { line: 0, col: 4 });
}

#[test]
fn move_left_wraps_to_previous_line() {
    let buf = test_buffer();
    let pos = Position { line: 1, col: 0 };
    let new_pos = buf.move_cursor(pos, MoveDirection::Left);
    assert_eq!(new_pos, Position { line: 0, col: 11 });
}

#[test]
fn move_right_within_line() {
    let buf = test_buffer();
    let pos = Position { line: 0, col: 5 };
    let new_pos = buf.move_cursor(pos, MoveDirection::Right);
    assert_eq!(new_pos, Position { line: 0, col: 6 });
}

#[test]
fn move_right_wraps_to_next_line() {
    let buf = test_buffer();
    let pos = Position { line: 0, col: 11 };
    let new_pos = buf.move_cursor(pos, MoveDirection::Right);
    assert_eq!(new_pos, Position { line: 1, col: 0 });
}

#[test]
fn move_up_and_down() {
    let buf = test_buffer();
    let pos = Position { line: 2, col: 5 };
    let new_pos = buf.move_cursor(pos, MoveDirection::Up);
    assert_eq!(new_pos, Position { line: 1, col: 5 });

    let new_pos = buf.move_cursor(pos, MoveDirection::Down);
    assert_eq!(new_pos, pos); // already at last line
}

#[test]
fn move_line_start_and_end() {
    let buf = test_buffer();
    let pos = Position { line: 1, col: 5 };
    assert_eq!(
        buf.move_cursor(pos, MoveDirection::LineStart),
        Position { line: 1, col: 0 }
    );
    assert_eq!(
        buf.move_cursor(pos, MoveDirection::LineEnd),
        Position { line: 1, col: 11 }
    );
}

#[test]
fn move_document_start_and_end() {
    let buf = test_buffer();
    assert_eq!(
        buf.move_cursor(Position { line: 2, col: 5 }, MoveDirection::DocumentStart),
        Position::origin()
    );
    assert_eq!(
        buf.move_cursor(Position::origin(), MoveDirection::DocumentEnd),
        Position { line: 2, col: 5 }
    );
}

#[test]
fn word_forward_motion() {
    let buf = test_buffer();
    assert_eq!(
        buf.move_cursor(Position::origin(), MoveDirection::WordForward),
        Position { line: 0, col: 6 }
    );
}

#[test]
fn word_backward_motion() {
    let buf = test_buffer();
    assert_eq!(
        buf.move_cursor(Position { line: 0, col: 11 }, MoveDirection::WordBackward),
        Position { line: 0, col: 6 }
    );
}

#[test]
fn word_end_motion() {
    let buf = test_buffer();
    assert_eq!(
        buf.move_cursor(Position::origin(), MoveDirection::WordEnd),
        Position { line: 0, col: 4 }
    );
}

#[test]
fn half_page_motion() {
    let buf = test_buffer();
    assert_eq!(
        buf.move_cursor(Position { line: 10, col: 0 }, MoveDirection::HalfPageUp),
        Position { line: 5, col: 0 }
    );
    assert_eq!(
        buf.move_cursor(Position::origin(), MoveDirection::HalfPageDown),
        Position { line: 5, col: 0 }
    );
}

#[test]
fn line_str_never_contains_line_endings() {
    let buf = test_buffer();
    for line in 0..buf.line_count() {
        let s = buf.line_str(line).expect("line should exist");
        assert!(!s.contains('\n'));
        assert!(!s.contains('\r'));
    }
}

#[test]
fn line_len_excludes_newline() {
    let buf = test_buffer();
    assert_eq!(buf.line_len(0), Some(11)); // "hello world"
    assert_eq!(buf.line_len(1), Some(11)); // "second line"
}
