use meow_core::{Buffer, Language, Position};

/// Replace `pattern` with `replacement` on a single line. Returns true if the
/// line changed.
pub(crate) fn substitute_line(
    buf: &mut Buffer,
    line: usize,
    pattern: &str,
    replacement: &str,
    global: bool,
) -> bool {
    let line_str = buf.line_str(line).unwrap_or_default();
    let new_line = if global {
        line_str.replace(pattern, replacement)
    } else {
        match line_str.find(pattern) {
            Some(idx) => {
                let mut out = String::with_capacity(line_str.len());
                out.push_str(&line_str[..idx]);
                out.push_str(replacement);
                out.push_str(&line_str[idx + pattern.len()..]);
                out
            }
            None => return false,
        }
    };
    if new_line == line_str {
        return false;
    }
    let start = buf.pos_to_char(Position { line, col: 0 });
    let end = start + line_str.chars().count();
    buf.delete_range(start, end);
    buf.insert_str(Position { line, col: 0 }, &new_line);
    true
}

/// Increment/decrement the first number at or after `pos.col` on its line.
pub(crate) fn edit_number(buf: &mut Buffer, pos: Position, delta: i64) -> Option<Position> {
    let line_str = buf.line_str(pos.line).unwrap_or_default();
    let chars: Vec<char> = line_str.chars().collect();
    let n = chars.len();
    let mut start = pos.col.min(n);
    while start < n && !chars[start].is_ascii_digit() {
        start += 1;
    }
    if start >= n {
        return Some(pos);
    }
    let mut end = start;
    while end < n && chars[end].is_ascii_digit() {
        end += 1;
    }
    let num_str: String = chars[start..end].iter().collect();
    let val: i64 = num_str.parse().unwrap_or(0i64).saturating_add(delta);
    let width = num_str.len();
    let new_num = format!("{val:0width$}", width = width);
    let line_start = buf.pos_to_char(Position {
        line: pos.line,
        col: 0,
    });
    buf.delete_range(line_start + start, line_start + end);
    buf.insert_str(
        Position {
            line: pos.line,
            col: start,
        },
        &new_num,
    );
    Some(Position {
        line: pos.line,
        col: start + new_num.chars().count(),
    })
}

/// Returns the line-comment prefix for a language, if any.
pub(crate) fn comment_prefix(language: Language) -> Option<&'static str> {
    match language {
        Language::Rust | Language::TypeScript | Language::JavaScript | Language::Go => Some("//"),
        Language::Python | Language::Toml => Some("#"),
        _ => None,
    }
}
