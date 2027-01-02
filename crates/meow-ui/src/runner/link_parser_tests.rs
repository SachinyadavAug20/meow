#[cfg(test)]
mod tests {
    use crate::runner::link_parser::*;

    #[test]
    fn parse_output_link_unix_line_only() {
        assert_eq!(
            parse_output_link("src/main.rs:10"),
            Some(("src/main.rs".to_string(), 10, None))
        );
    }

    #[test]
    fn parse_output_link_unix_line_and_col() {
        assert_eq!(
            parse_output_link("crates/meow-ui/src/runner_state.rs:42:7"),
            Some((
                "crates/meow-ui/src/runner_state.rs".to_string(),
                42,
                Some(7),
            ))
        );
    }

    #[test]
    fn parse_output_link_zero_line() {
        assert_eq!(
            parse_output_link("main.rs:0"),
            Some(("main.rs".to_string(), 0, None))
        );
    }

    #[test]
    fn parse_output_link_windows() {
        assert_eq!(
            parse_output_link(r#"C:\Users\foo\bar.rs:10"#),
            Some((r#"C:\Users\foo\bar.rs"#.to_string(), 10, None))
        );
    }
    #[test]
    fn parse_output_link_utf8() {
        assert_eq!(
            parse_output_link("src/ファイル.rs:10"),
            Some(("src/ファイル.rs".to_string(), 10, None))
        );
    }
    #[test]
    fn parse_output_link_rejects_no_extension() {
        assert!(parse_output_link("foo:10").is_none());
        assert!(parse_output_link("foo:10:5").is_none());
        assert!(parse_output_link(".bashrc:10").is_none());
    }
    #[test]
    fn parse_output_link_rejects_invalid_digits() {
        assert!(parse_output_link("foo.bar:10:abc").is_none());
    }
    #[test]
    fn parse_output_link_rejects_non_links() {
        assert!(parse_output_link("no link here").is_none());
        assert!(parse_output_link("").is_none());
        assert!(parse_output_link("version:1.0.0").is_none());
    }
    #[test]
    fn parse_output_link_trailing_text() {
        assert_eq!(
            parse_output_link("src/lib.rs:10:5: error: unused variable"),
            Some(("src/lib.rs".to_string(), 10, Some(5)))
        );
    }

    #[test]
    fn parse_output_link_parts_splits_prefix_and_suffix() {
        // `parse_output_link` treats everything before the matching colon as
        // the path, so a leading prefix becomes part of `path`.
        assert_eq!(
            parse_output_link_parts("Compiling src/lib.rs:10:5 warning: unused"),
            Some((
                "Compiling ".to_string(),
                "Compiling src/lib.rs".to_string(),
                10,
                Some(5),
                " warning: unused".to_string(),
            ))
        );
        assert_eq!(
            parse_output_link_parts("src/main.rs:10"),
            Some((
                "".to_string(),
                "src/main.rs".to_string(),
                10,
                None,
                "".to_string()
            ))
        );
    }

    #[test]
    fn parse_output_link_parts_rejects_non_links() {
        assert!(parse_output_link_parts("no link here").is_none());
    }
}
