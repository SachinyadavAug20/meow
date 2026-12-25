fn jump_word_left(buf: &str, cursor: usize) -> usize {
    let c = cursor.min(buf.chars().count());
    if c == 0 {
        return 0;
    }
    let byte = cursor_byte_offset(buf, c);
    let prefix = &buf[..byte];
    let trimmed = prefix.trim_end();
    let trimmed_len_chars = trimmed.chars().count();
    if trimmed_len_chars == 0 {
        return 0;
    }
    // Find the start of the last word in the trimmed prefix.
    let mut cut = trimmed_len_chars;
    let mut prev_was_ws = true;
    for (i, ch) in trimmed.char_indices().rev() {
        let is_ws = ch.is_whitespace();
        if is_ws && !prev_was_ws {
            cut = trimmed[..i].chars().count() + 1;
            break;
        }
        prev_was_ws = is_ws;
        cut = i;
    }
    cut
}

/// Jump the cursor right to the end of the current/next word.
fn jump_word_right(buf: &str, cursor: usize) -> usize {
}
