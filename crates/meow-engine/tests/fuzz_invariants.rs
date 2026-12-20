use meow_core::{Buffer, KeyInput, Position};
use meow_engine::{EditorSession, workspace::Workspace};

/// Deterministic xorshift RNG — zero external crates.
struct Rng(u64);
impl Rng {
    fn new(seed: u64) -> Self {
        Self(seed)
    }
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[self.below(v.len())]
    }
}

/// The active buffer's full text as a vector of lines.
fn buf_lines(ws: &Workspace) -> Vec<String> {
    let buf = ws.active_buffer().unwrap();
    (0..buf.line_count())
        .map(|i| buf.line_str(i).unwrap_or_default())
        .collect()
}

/// Assert the core invariants that must hold after every single keystroke.
fn assert_invariants(session: &EditorSession, seed: u64, step: usize) {
    let buf = session.workspace.active_buffer().unwrap();
    let line_count = buf.line_count();
    let cursor = buf.cursor_position();
    let line_len = buf.line_len(cursor.line).unwrap_or(0);

    assert!(
        line_count >= 1,
        "seed {seed} step {step}: line_count() < 1 ({line_count})"
    );
    assert!(
        cursor.line < line_count,
        "seed {seed} step {step}: cursor.line {} >= line_count {}",
        cursor.line,
        line_count
    );
    assert!(
        cursor.col <= line_len,
        "seed {seed} step {step}: cursor.col {} > line_len {} on line {}",
        cursor.col,
        line_len,
        cursor.line
    );
    // In Normal mode on a non-empty line, the cursor must be on a real char.
    if matches!(session.vim.mode, meow_core::Mode::Normal) && line_len > 0 {
        assert!(
            cursor.col < line_len,
            "seed {seed} step {step}: cursor.col {} == line_len {} in Normal mode",
            cursor.col,
            line_len
        );
    }
    assert!(
        session.workspace.scroll_top < line_count,
        "seed {seed} step {step}: scroll_top {} >= line_count {}",
        session.workspace.scroll_top,
        line_count
    );

    // Every highlight span must have valid UTF-8 char boundaries.
    let highlighter = meow_engine::syntax::Highlighter::new();
    for line in 0..line_count {
        let text = buf.line_str(line).unwrap_or_default();
        let lang = buf.language;
        for span in highlighter.highlight_line(lang, &text) {
            assert!(
                span.start_byte <= span.end_byte && span.end_byte <= text.len(),
                "seed {seed} step {step}: invalid span {:?} on line {} (len {})",
                span,
                line,
                text.len()
            );
        }
    }
    let _ = buf_lines;
}

/// Every key the fuzzer may fire. Covers Normal/Insert/Visual/Command/Search
/// plus mode switches into the Explorer (`Ctrl+f`) and LiveGrep (`Ctrl+g`).
fn key_pool() -> Vec<KeyInput> {
    use KeyInput::*;
    vec![
        Char('a'),
        Char('b'),
        Char('c'),
        Char('d'),
        Char('e'),
        Char('f'),
        Char('g'),
        Char('h'),
        Char('i'),
        Char('j'),
        Char('k'),
        Char('l'),
        Char('n'),
        Char('o'),
        Char('p'),
        Char('r'),
        Char('s'),
        Char('u'),
        Char('v'),
        Char('w'),
        Char('x'),
        Char('y'),
        Char('z'),
        Char('V'),
        Char('0'),
        Char('$'),
        Char(':'),
        Char('/'),
        Char('?'),
        Char('*'),
        Char('#'),
        Char('N'),
        Char('R'),
        Char('q'),
        Char(' '),
        Esc,
        Enter,
        Backspace,
        Delete,
        Tab,
        Up,
        Down,
        Left,
        Right,
        Home,
        End,
        PageUp,
        PageDown,
        Ctrl('f'),
        Ctrl('g'),
        Ctrl('r'),
        Ctrl('u'),
        Ctrl('c'),
    ]
}

fn run_seed(seed: u64, steps: usize) -> Result<(), String> {
    let mut rng = Rng::new(seed);
    let pool = key_pool();

    // Four test buffers: empty, 1-line, multi-line, and UTF-8/emoji/symbols.
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let toml_path = std::path::Path::new(manifest_dir).join("../../Cargo.toml");
    let toml_text = std::fs::read_to_string(&toml_path).unwrap_or_default();

    let texts: [&str; 4] = [
        "",
        "hello world",
        &toml_text,
        "héllö wörld 🚀\nαβγ δελτα\nline with \t tabs and \u{00A0} nbsp\n",
    ];

    for (buf_idx, text) in texts.iter().enumerate() {
        let mut session = EditorSession::new(Workspace::new());
        session.workspace.buffers.push(Buffer::empty());
        let buf = session.workspace.active_buffer_mut().unwrap();
        buf.insert_str(Position::origin(), text);
        buf.set_cursor_position(Position::origin());

        for step in 0..steps {
            let key = rng.pick(&pool).clone();
            let key_msg = format!("{key:?}");
            let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                session.handle_key(key.clone());
            }))
            .is_err();
            if panicked {
                return Err(format!(
                    "seed {seed} buffer {buf_idx} step {step}: PANIC on key {key_msg}"
                ));
            }
            assert_invariants(&session, seed, buf_idx * steps + step);
        }
    }
    Ok(())
}

#[test]
fn fuzz_invariants() {
    let steps = 2000;
    // A small, fixed set of seeds so the test is deterministic and fast.
    let seeds: [u64; 8] = [1, 2, 3, 4, 5, 6, 7, 8];
    for &seed in &seeds {
        if let Err(msg) = run_seed(seed, steps) {
            panic!("{msg}");
        }
    }
}
