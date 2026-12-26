use meow_core::{KeyInput, Position};
use meow_engine::{EditorSession, workspace::Workspace};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static ORACLE_COUNTER: AtomicUsize = AtomicUsize::new(0);

/// Parse meow keys into KeyInputs (supports <Esc>, <CR>, <BS>, <C-x> etc.).
fn parse_keys(s: &str) -> Vec<KeyInput> {
    let mut out = Vec::new();
    let mut chars = s.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '<' {
            let mut tok = String::from("<");
            while let Some(&c) = chars.peek() {
                tok.push(c);
                chars.next();
                if c == '>' {
                    break;
                }
            }
            match tok.as_str() {
                "<Esc>" => out.push(KeyInput::Esc),
                "<CR>" => out.push(KeyInput::Enter),
                "<BS>" => out.push(KeyInput::Backspace),
                "<Tab>" => out.push(KeyInput::Tab),
                "<Del>" => out.push(KeyInput::Delete),
                "<Up>" => out.push(KeyInput::Up),
                "<Down>" => out.push(KeyInput::Down),
                "<Left>" => out.push(KeyInput::Left),
                "<Right>" => out.push(KeyInput::Right),
                t if t.starts_with("<C-") && t.ends_with('>') => {
                    let c = t[3..t.len() - 1].chars().next().unwrap_or(' ');
                    out.push(KeyInput::Ctrl(c));
                }
                _ => {}
            }
        } else {
            out.push(KeyInput::Char(ch));
        }
    }
    out
}

/// Run meow's EditorSession on `init_text` with `keys`, returning (lines, cursor).
fn run_meow(init_text: &str, keys: &str) -> (Vec<String>, (usize, usize)) {
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    let buf = ws.active_buffer_mut().unwrap();
    buf.insert_str(Position::origin(), init_text);
    buf.set_cursor_position(Position::origin());
    let mut session = EditorSession::new(ws);
    for key in parse_keys(keys) {
        session.handle_key(key);
    }
    let ws = session.workspace;
    let buf = ws.active_buffer().unwrap();
    let lines: Vec<String> = (0..buf.line_count())
        .map(|i| buf.line_str(i).unwrap_or_default())
        .collect();
    let cur = buf.cursor_position();
    (lines, (cur.line, cur.col))
}

/// Run real nvim headless on `init_text` with `keys`, returning (lines, cursor).
/// Requires the `nvim` binary. Returns `None` if nvim is unavailable or fails,
/// so the caller can skip gracefully instead of asserting against empty lines.
///
/// Drives nvim with inline Lua that reads `NVIM_ORACLE_KEYS`, replays them with
/// `:normal!`, then prints the buffer lines and cursor between `LINES_START`/
/// `LINES_END` markers. No external `.lua` file is required.
fn run_nvim(init_text: &str, keys: &str) -> Option<(Vec<String>, (usize, usize))> {
    let init_path = std::env::temp_dir().join(format!(
        "meow-oracle-init-{}-{}.txt",
        std::process::id(),
        ORACLE_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&init_path, init_text).ok()?;
    let lua = "local k=os.getenv('NVIM_ORACLE_KEYS');local t=vim.api.nvim_replace_termcodes(k,true,false,true);vim.api.nvim_command('normal! '..t);io.stdout:write('LINES_START\\n');local n=vim.api.nvim_buf_line_count(0);for i=0,n-1 do local l=vim.api.nvim_buf_get_lines(0,i,i+1,false)[1] or '';io.stdout:write('L:'..l..'\\n') end;io.stdout:write('LINES_END\\n');local c=vim.api.nvim_win_get_cursor(0);io.stdout:write('CURSOR '..c[1]..' '..c[2]..'\\n');io.stdout:flush()";
    let child = Command::new("nvim")
        .args(["--headless", "-u", "NONE", "-n", init_path.to_str()?])
        .env("NVIM_ORACLE_INIT", init_path.to_str()?)
        .env("NVIM_ORACLE_KEYS", keys)
        .arg("-c")
        .arg(format!("lua {lua}"))
        .arg("-c")
        .arg("qa!")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    let output = child.wait_with_output().ok()?;
    if !output.status.success() {
        let _ = std::fs::remove_file(&init_path);
        return None;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let _ = std::fs::remove_file(&init_path);
    let mut lines_section = false;
    let mut lines = Vec::new();
    let mut cursor = (0, 0);
    for ln in stdout.lines() {
        if ln == "LINES_START" {
            lines_section = true;
            continue;
        }
        if ln == "LINES_END" {
            lines_section = false;
            continue;
        }
        if lines_section {
            lines.push(ln.strip_prefix("L:").unwrap_or(ln).to_string());
            continue;
        }
        if let Some(rest) = ln.strip_prefix("CURSOR ") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            if parts.len() == 2 {
                // nvim reports a 1-based line; meow uses 0-based positions.
                // Normalize so the oracle comparison is apples-to-apples.
                let nvim_line = parts[0].parse::<usize>().unwrap_or(0);
                cursor = (nvim_line.saturating_sub(1), parts[1].parse().unwrap_or(0));
            }
        }
    }
    Some((lines, cursor))
}

macro_rules! oracle_case {
    ($name:ident, $init:expr, $keys:expr) => {
        #[allow(non_snake_case)]
        #[test]
        fn $name() {
            let (m_lines, m_cur) = run_meow($init, $keys);
            let Some((n_lines, n_cur)) = run_nvim($init, $keys) else {
                eprintln!("SKIP: nvim unavailable for {}", stringify!($name));
                return;
            };
            assert_eq!(
                m_lines, n_lines,
                "oracle mismatch for keys={:?} init={:?}\n meow={:?}\n nvim ={:?}",
                $keys, $init, m_lines, n_lines
            );
            assert_eq!(
                m_cur, n_cur,
                "oracle cursor mismatch for keys={:?} init={:?}\n meow={:?}\n nvim ={:?}",
                $keys, $init, m_cur, n_cur
            );
        }
    };
}

// =========================================================================
// o / O — open line below / above, copy leading whitespace, never split line
// =========================================================================
oracle_case!(oracle_o_below_col0, "foo\nbar", "o<Esc>");
oracle_case!(oracle_o_below_midline, "abc def", "o<Esc>");
oracle_case!(oracle_o_below_lastline, "first\nsecond", "Go<Esc>");
oracle_case!(oracle_o_indent, "  foo\nbar", "o<Esc>");
oracle_case!(oracle_o_above_col0, "foo\nbar", "O<Esc>");
oracle_case!(oracle_o_above_midline, "abc def", "O<Esc>");
oracle_case!(oracle_o_above_firstline, "foo\nbar", "O<Esc>");
oracle_case!(oracle_o_indented_line, "    let x = 1;", "o<Esc>");

// =========================================================================
// i / a / I / A + <BS>
// =========================================================================
oracle_case!(oracle_i_midline, "hello world", "wi<Esc>");
oracle_case!(oracle_a_after_char, "hello", "la<Esc>");
oracle_case!(oracle_a_empty_line, "", "a<Esc>");
oracle_case!(oracle_I_indented, "    foo", "I<Esc>");
oracle_case!(oracle_I_blank, "    ", "I<Esc>");
oracle_case!(oracle_A_eol, "abc", "A<Esc>");

// =========================================================================
// x / X / s / S / cc / r / R / J / gJ / ~
// =========================================================================
oracle_case!(oracle_x_delete_char, "hello", "lx<Esc>");
oracle_case!(oracle_X_delete_before, "hello", "llX<Esc>");
oracle_case!(oracle_x_on_empty_line, "", "x<Esc>");
oracle_case!(oracle_s_substitute, "hello", "sx<Esc>");
oracle_case!(oracle_S_clear_line, "  hello", "S<Esc>");
oracle_case!(oracle_cc_clear_line, "  hello", "cc<Esc>");
oracle_case!(oracle_r_replace, "hello", "lrx<Esc>");
oracle_case!(oracle_r_empty_line, "", "r<Esc>");
oracle_case!(oracle_J_join, "hello\nworld", "J<Esc>");
oracle_case!(oracle_gJ_join, "hello\nworld", "gJ<Esc>");
oracle_case!(oracle_tilde_toggle, "hello", "l~<Esc>");

// =========================================================================
// p / P — linewise and charwise
// =========================================================================
oracle_case!(oracle_yy_p_linewise, "hello\nworld", "yyjp<Esc>");
oracle_case!(oracle_yy_P_linewise, "hello\nworld", "yyjP<Esc>");
oracle_case!(oracle_dd_p_last_line, "first\nsecond", "ddp<Esc>");
oracle_case!(oracle_yw_p_charwise, "hello world", "yw<Esc>p<Esc>");

// =========================================================================
// Motions: w W b B e E 0 ^ $ g_ gg G 3G %
// =========================================================================
oracle_case!(oracle_w_word, "hello world", "w<Esc>");
oracle_case!(oracle_W_WORD, "hello world", "W<Esc>");
oracle_case!(oracle_b_back, "hello world", "ewb<Esc>");
oracle_case!(oracle_e_end, "hello world", "e<Esc>");
oracle_case!(oracle_0_col0, "hello", "0<Esc>");
oracle_case!(oracle_caret_first_nonblank, "  hello", "^<Esc>");
oracle_case!(oracle_dollar_eol, "hello", "$<Esc>");
oracle_case!(oracle_g__last_nonblank, "hello  ", "g_<Esc>");
oracle_case!(oracle_gg_docstart, "a\nb\nc", "gg<Esc>");
oracle_case!(oracle_G_docend, "a\nb\nc", "G<Esc>");
oracle_case!(oracle_3G_line3, "a\nb\nc", "3G<Esc>");
oracle_case!(oracle_pct_paren, "(foo)", "%<Esc>");

// =========================================================================
// f F t T ; , and operators df) ct"
// =========================================================================
oracle_case!(oracle_f_find, "foo(bar)", "f)<Esc>");
oracle_case!(oracle_t_till, "foo(bar)", "t)<Esc>");
oracle_case!(oracle_semicolon_repeat, "a.b.c", "f.;<Esc>");
oracle_case!(oracle_comma_reverse, "a.b.c", "f.,<Esc>");
oracle_case!(oracle_df_delete_till_paren, "foo(bar)", "df)<Esc>");
oracle_case!(oracle_ct_change_till_quote, "say \"hi\"", "ct\"<Esc>");

// =========================================================================
// dd / 2dd / dj / dk / d2j / dw / de / cw / d$ / D / C
// =========================================================================
oracle_case!(oracle_dd_first, "a\nb\nc", "dd<Esc>");
oracle_case!(oracle_dd_last, "a\nb\nc", "Gdd<Esc>");
oracle_case!(oracle_2dd, "a\nb\nc", "2dd<Esc>");
oracle_case!(oracle_dj, "a\nb\nc", "dj<Esc>");
oracle_case!(oracle_dw, "hello world", "dw<Esc>");
oracle_case!(oracle_de, "hello world", "de<Esc>");
oracle_case!(oracle_cw_like_ce, "hello world", "cw<Esc>");
oracle_case!(oracle_d_delete_eol, "hello", "d$<Esc>");
oracle_case!(oracle_D_delete_eol, "hello", "D<Esc>");
oracle_case!(oracle_C_change_eol, "hello", "C<Esc>");

// =========================================================================
// Text objects: ci" di{ da( yiw
// =========================================================================
oracle_case!(oracle_ci_quotes, "say \"hi\"", "ci\"<Esc>");
oracle_case!(oracle_di_brace, "fn f() { body }", "di{<Esc>");
oracle_case!(oracle_da_paren, "foo(bar)", "da(<Esc>");
oracle_case!(oracle_yiw_yank, "hello world", "yiw<Esc>");

// =========================================================================
// Undo / redo / dot repeat
// =========================================================================
oracle_case!(oracle_undo_insert, "hello", "ix<Esc>u<Esc>");
oracle_case!(oracle_dot_repeat_delete, "hello world", "dw.<Esc>");

// =========================================================================
// Linewise deletes: dd / [count]dd / dj / dk / d2j / d2k / dG / dgg
// =========================================================================
oracle_case!(oracle_dd_middle, "a\nb\nc", "jdd<Esc>");
oracle_case!(oracle_dd_single_line, "hello", "dd<Esc>");
oracle_case!(oracle_2dd_three_lines, "a\nb\nc", "2dd<Esc>");
oracle_case!(oracle_dj_two_lines, "a\nb\nc", "dj<Esc>");
oracle_case!(oracle_dk_from_mid, "a\nb\nc", "jdk<Esc>");
oracle_case!(oracle_d2j_three, "a\nb\nc\nd", "d2j<Esc>");
oracle_case!(oracle_d2k_from_last, "a\nb\nc\nd", "Gd2k<Esc>");
oracle_case!(oracle_dk_at_first_line, "a\nb", "dk<Esc>");
oracle_case!(oracle_dj_at_last_line, "a\nb", "Gdj<Esc>");
oracle_case!(oracle_dG_to_end, "a\nb\nc", "dG<Esc>");
oracle_case!(oracle_dgg_from_last, "a\nb\nc", "Gdgg<Esc>");

// Linewise & EOL shorthands: D / C / cc / S / s / x / X / r
oracle_case!(oracle_D_to_eol, "hello", "llD<Esc>");
oracle_case!(oracle_C_to_eol, "hello", "llC<Esc>");
oracle_case!(oracle_cc_keep_indent, "  hello", "cc<Esc>");
oracle_case!(oracle_S_keep_indent, "  hello", "S<Esc>");
oracle_case!(oracle_s_substitute_char, "hello", "llsx<Esc>");
oracle_case!(oracle_x_delete_under, "hello", "lx<Esc>");
oracle_case!(oracle_r_replace_in_place, "hello", "lrx<Esc>");

// Linewise / charwise paste: p / P
oracle_case!(oracle_dd_p_below, "first\nsecond", "ddp<Esc>");
oracle_case!(oracle_dd_P_above, "first\nsecond", "ddP<Esc>");
oracle_case!(oracle_yy_p_below, "hello\nworld", "yyp<Esc>");
oracle_case!(oracle_yy_P_above, "hello\nworld", "yyP<Esc>");
oracle_case!(oracle_Y_charwise_eol, "hello", "Y<Esc>");

// Motions: w / b / e / 0 / ^ / $ / g_ with sticky curswant
oracle_case!(oracle_w_to_next_word, "hello world", "w<Esc>");
oracle_case!(oracle_b_to_prev_word, "hello world", "wb<Esc>");
oracle_case!(oracle_e_word_end, "hello world", "e<Esc>");
oracle_case!(oracle_dollar_then_up_down, "a\nbb\nccc", "$jk<Esc>");
oracle_case!(oracle_g__then_up_down, "a  \nbb  \nccc", "g_jk<Esc>");

// Find-char motions: f / F / t / T / ; / , with operators
oracle_case!(oracle_df_delete_to_char, "foo(bar)", "df)<Esc>");
oracle_case!(oracle_dt_delete_till_char, "foo(bar)", "dt)<Esc>");
oracle_case!(oracle_df_with_count, "a.b.c.d", "d2f.<Esc>");
oracle_case!(oracle_semicolon_repeat_find, "a.b.c", "f.;<Esc>");

// Text objects: ci" (seek forward when not inside), di", ca", ciw, daw
oracle_case!(
    oracle_ci_quotes_seek_forward,
    "say \"hi\" there",
    "ci\"<Esc>"
);
oracle_case!(oracle_di_quotes, "say \"hi\"", "di\"<Esc>");
oracle_case!(oracle_ca_quotes, "say \"hi\"", "ca\"<Esc>");
oracle_case!(oracle_ciw_word, "hello world", "ciw<Esc>");
oracle_case!(oracle_daw_word, "hello world", "daw<Esc>");
oracle_case!(oracle_ci_paren, "foo(bar)", "ci(<Esc>");

// Visual mode: v / V operators
oracle_case!(oracle_ve_delete, "hello world", "ve<Esc>d<Esc>");
oracle_case!(oracle_Vjd_delete_lines, "a\nb\nc", "Vjd<Esc>");

// Join / indent / dot / undo
oracle_case!(oracle_J_join_space, "hello\nworld", "J<Esc>");
oracle_case!(oracle_gJ_join_raw, "hello\nworld", "gJ<Esc>");
oracle_case!(oracle_shift_right, "foo\nbar", ">>><Esc>");
oracle_case!(oracle_dot_after_dd, "a\nb\nc", "dd.<Esc>");
oracle_case!(oracle_dot_after_cw, "hello world", "cwX<Esc>.");
oracle_case!(oracle_undo_then_redo, "hello", "ix<Esc>u<Esc><C-r>");
