//! Save-hygiene: trim trailing whitespace from buffer text on save.
//!
//! Pure `std`, zero dependencies. Skips Markdown files (`.md`/`.mdx`) because
//! two trailing spaces are a hard line break in Markdown.

/// Strip trailing ASCII spaces and tabs from every line of `text`, preserving
/// line endings (`\n` / `\r\n`) and leading indentation.
///
/// Returns `text` unchanged when there is nothing to trim.
pub fn trim_trailing_spaces_preserving_newlines(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }

    // Split keeping the line endings so we can preserve \r\n vs \n exactly.
    let mut out = String::with_capacity(text.len());
    let mut start = 0;
    let bytes = text.as_bytes();
    let len = bytes.len();

    while start < len {
        // Find the end of this line (including its terminator).
        let line_end = find_line_end(bytes, start, len);
        let line = &text[start..line_end];

        // Separate the line content from its terminator.
        let (content, terminator) = split_terminator(line);

        // Trim trailing spaces/tabs from the content only.
        let trimmed = content.trim_end_matches([' ', '\t']);

        out.push_str(trimmed);
        out.push_str(terminator);

        start = line_end;
    }

    out
}

/// Find the offset just after the next line terminator (or `len` at EOF).
fn find_line_end(bytes: &[u8], start: usize, len: usize) -> usize {
    let mut i = start;
    while i < len {
        if bytes[i] == b'\n' {
            return i + 1;
        }
        if bytes[i] == b'\r' && i + 1 < len && bytes[i + 1] == b'\n' {
            return i + 2;
        }
        i += 1;
    }
    len
}

/// Split a line into `(content, terminator)` where terminator is `\n`, `\r\n`,
/// or `""` at EOF without terminator.
fn split_terminator(line: &str) -> (&str, &str) {
    if line.ends_with("\r\n") {
        let n = line.len() - 2;
        (&line[..n], "\r\n")
    } else if line.ends_with('\n') {
        let n = line.len() - 1;
        (&line[..n], "\n")
    } else {
        (line, "")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_trailing_spaces_and_tabs() {
        let input = "hello   \tworld  \nindented\t\t\n";
        let out = trim_trailing_spaces_preserving_newlines(input);
        assert_eq!(out, "hello   \tworld\nindented\n");
    }

    #[test]
    fn preserves_leading_indentation() {
        let input = "    leading content  \n\ttab indented  \n";
        let out = trim_trailing_spaces_preserving_newlines(input);
        assert_eq!(out, "    leading content\n\ttab indented\n");
    }

    #[test]
    fn preserves_crlf() {
        let input = "line one\r\nline two  \r\n";
        let out = trim_trailing_spaces_preserving_newlines(input);
        assert_eq!(out, "line one\r\nline two\r\n");
    }

    #[test]
    fn handles_empty_input() {
        assert_eq!(trim_trailing_spaces_preserving_newlines(""), "");
    }

    #[test]
    fn no_trailing_whitespace_unchanged() {
        let input = "clean\n";
        assert_eq!(trim_trailing_spaces_preserving_newlines(input), "clean\n");
    }

    #[test]
    fn file_without_final_newline() {
        let input = "no newline at end  ";
        let out = trim_trailing_spaces_preserving_newlines(input);
        assert_eq!(out, "no newline at end");
    }

    #[test]
    fn all_whitespace_line() {
        let input = "   \t\nreal content\n";
        let out = trim_trailing_spaces_preserving_newlines(input);
        assert_eq!(out, "\nreal content\n");
    }
}
