//! Zero-dependency CLI argument parsing for `meow`.
//!
//! Handles `file.rs:42`, `file.rs:42:10`, `--version`/`-V`, `--help`/`-h`.
//! No external CLI crates — pure std only.

use std::path::PathBuf;

/// A file to open, optionally at a 1-based line and column.
///
/// `line`/`col` are 1-based as they appear in compiler/stack-trace output;
/// callers convert to 0-based before positioning the cursor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileTarget {
    pub path: PathBuf,
    pub line: Option<usize>,
    pub col: Option<usize>,
}

/// The action to take after parsing CLI args.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CliAction {
    /// Print usage and exit.
    Help,
    /// Print version and exit.
    Version,
    /// Open `files` (at their optional line/col) in `workspace` (if given).
    Open {
        workspace: Option<PathBuf>,
        files: Vec<FileTarget>,
    },
}

/// Parse CLI args into a [`CliAction`].
///
/// Trailing `:line` or `:line:col` is split off an argument only when the
/// full argument does **not** already exist as a literal path on disk AND the
/// suffix segments parse as positive `usize`s. Windows drive letters like
/// `C:\foo.rs:10:2` are handled safely (the `C:` colon is not treated as a
/// separator).
pub fn parse_cli_args<I: IntoIterator<Item = String>>(args: I) -> CliAction {
    let args: Vec<String> = args.into_iter().collect();

    // Fast-path: help/version flags anywhere in the args.
    for arg in &args {
        match arg.as_str() {
            "-h" | "--help" => return CliAction::Help,
            "-V" | "--version" => return CliAction::Version,
            _ => {}
        }
    }

    let mut files: Vec<FileTarget> = Vec::new();
    let mut workspace: Option<PathBuf> = None;

    for arg in &args {
        let target = parse_file_target(arg);
        // The first existing directory becomes the workspace root.
        if workspace.is_none() && target.path.is_dir() {
            workspace = Some(target.path.clone());
        } else {
            files.push(target);
        }
    }

    CliAction::Open { workspace, files }
}

/// Parse a single argument into a [`FileTarget`], splitting off a trailing
/// `:line` or `:line:col` when appropriate.
fn parse_file_target(arg: &str) -> FileTarget {
    let path = PathBuf::from(arg);
    // If the full argument is an existing path, use it as-is (no line/col).
    if path.exists() {
        return FileTarget {
            path,
            line: None,
            col: None,
        };
    }
    // Try `:line:col` (rightmost colon separates col, next separates line).
    if let Some((rest, col_str)) = arg.rsplit_once(':')
        && let Ok(col) = col_str.parse::<usize>()
        && col > 0
    {
        // Try `:line:col`.
        if let Some((path_str, line_str)) = rest.rsplit_once(':')
            && let Ok(line) = line_str.parse::<usize>()
            && line > 0
            && !is_windows_drive_letter(path_str)
        {
            return FileTarget {
                path: PathBuf::from(path_str),
                line: Some(line),
                col: Some(col),
            };
        }
        // Try `:line` only (no col) — `rest` is the path.
        if !is_windows_drive_letter(rest) {
            return FileTarget {
                path: PathBuf::from(rest),
                line: Some(col),
                col: None,
            };
        }
    }
    FileTarget {
        path,
        line: None,
        col: None,
    }
}

/// Returns `true` if `s` is exactly a Windows drive letter (`C:` or `c:`),
/// which must not be split as a `file:line` separator.
fn is_windows_drive_letter(s: &str) -> bool {
    let bytes = s.as_bytes();
    bytes.len() == 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

impl CliAction {
    /// Print the version line (`meow <version>`).
    pub fn print_version(&self) {
        if let CliAction::Version = self {
            println!("meow {}", env!("CARGO_PKG_VERSION"));
        }
    }

    /// Print a concise usage summary.
    pub fn print_help(&self) {
        if let CliAction::Help = self {
            eprintln!(
                "meow {} — zero-bloat code editor\n\
                 \n\
                 USAGE:\n\
                     meow [OPTIONS] [FILE]... [-- line:col]\n\
                 \n\
                 ARGS:\n\
                     <FILE>...          File(s) to open. Append :line or :line:col\n\
                                                      to open at a position.\n\
                     <WORKSPACE>        Directory to use as the workspace root.\n\
                 \n\
                 OPTIONS:\n\
                     -h, --help         Print this help message\n\
                     -V, --version      Print version\n",
                env!("CARGO_PKG_VERSION")
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn help_and_version_flags() {
        assert!(matches!(
            parse_cli_args(["meow".into(), "--help".into()]),
            CliAction::Help
        ));
        assert!(matches!(
            parse_cli_args(["meow".into(), "-h".into()]),
            CliAction::Help
        ));
        assert!(matches!(
            parse_cli_args(["meow".into(), "--version".into()]),
            CliAction::Version
        ));
        assert!(matches!(
            parse_cli_args(["meow".into(), "-V".into()]),
            CliAction::Version
        ));
    }

    #[test]
    fn plain_file_no_line_col() {
        let action = parse_cli_args(["src/lib.rs".into()]);
        let CliAction::Open { files, .. } = action else {
            panic!("expected Open");
        };
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].path, PathBuf::from("src/lib.rs"));
        assert_eq!(files[0].line, None);
        assert_eq!(files[0].col, None);
    }

    #[test]
    fn file_with_line() {
        let action = parse_cli_args(["src/lib.rs:42".into()]);
        let CliAction::Open { files, .. } = action else {
            panic!("expected Open");
        };
        assert_eq!(files[0].path, PathBuf::from("src/lib.rs"));
        assert_eq!(files[0].line, Some(42));
        assert_eq!(files[0].col, None);
    }

    #[test]
    fn file_with_line_and_col() {
        let action = parse_cli_args(["src/lib.rs:42:10".into()]);
        let CliAction::Open { files, .. } = action else {
            panic!("expected Open");
        };
        assert_eq!(files[0].path, PathBuf::from("src/lib.rs"));
        assert_eq!(files[0].line, Some(42));
        assert_eq!(files[0].col, Some(10));
    }

    #[test]
    fn windows_drive_letter_is_not_split() {
        // `C:\foo.rs:10:2` — the `C:` colon is a drive letter, not a separator.
        let action = parse_cli_args([r"C:\foo.rs:10:2".into()]);
        let CliAction::Open { files, .. } = action else {
            panic!("expected Open");
        };
        assert_eq!(files[0].path, PathBuf::from(r"C:\foo.rs"));
        assert_eq!(files[0].line, Some(10));
        assert_eq!(files[0].col, Some(2));
    }

    #[test]
    fn existing_path_is_not_split() {
        // `/tmp` (or cwd) exists, so no :line split even if it contains a colon-like pattern.
        let action = parse_cli_args([".".into()]);
        let CliAction::Open { workspace, files } = action else {
            panic!("expected Open");
        };
        assert!(workspace.is_some());
        assert!(files.is_empty());
    }

    #[test]
    fn first_directory_is_workspace() {
        let action = parse_cli_args([".".into(), "src/lib.rs:5".into()]);
        let CliAction::Open { workspace, files } = action else {
            panic!("expected Open");
        };
        assert!(workspace.is_some());
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].line, Some(5));
    }

    #[test]
    fn line_and_col_must_be_positive() {
        // `:0` is not positive → treated as a plain path (no split).
        let action = parse_cli_args(["foo.rs:0".into()]);
        let CliAction::Open { files, .. } = action else {
            panic!("expected Open");
        };
        assert_eq!(files[0].line, None);
        assert_eq!(files[0].path, PathBuf::from("foo.rs:0"));
    }

    #[test]
    fn print_version_and_help() {
        CliAction::Version.print_version();
        CliAction::Help.print_help();
        // Non-Version/Help are no-ops.
        CliAction::Open {
            workspace: None,
            files: vec![],
        }
        .print_version();
        CliAction::Open {
            workspace: None,
            files: vec![],
        }
        .print_help();
    }
}
