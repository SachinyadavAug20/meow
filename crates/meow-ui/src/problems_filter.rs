//! Pure filter and grouping helpers for the Problems drawer.
//!
//! Provides severity filtering, optional text substring filtering, and
//! file grouping for LSP diagnostics. Pure logic so it can be unit-tested in
//! isolation without any GUI dependencies.

use meow_engine::lsp_diagnostics::{DiagnosticSeverity, EngineDiagnostic};
use std::path::PathBuf;

/// Severity filter applied to the Problems drawer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SeverityFilter {
    #[default]
    All,
    Errors,
    Warnings,
    Info,
}

/// The active Problems drawer filter: severity + optional text substring.
#[derive(Debug, Clone, Default)]
pub struct ProblemsFilter {
    pub severity: SeverityFilter,
    pub text: String,
}

/// A file group: all diagnostics for one path, in diagnostic order.
#[derive(Debug, Clone)]
pub struct ProblemGroup {
    pub path: PathBuf,
    pub diagnostics: Vec<EngineDiagnostic>,
}

/// `(errors, warnings, infos, hints)` counts across `items`.
pub fn counts_by_severity(items: &[(PathBuf, EngineDiagnostic)]) -> (usize, usize, usize, usize) {
    let mut errors = 0usize;
    let mut warnings = 0usize;
    let mut infos = 0usize;
    let mut hints = 0usize;
    for (_, d) in items {
        match d.severity {
            DiagnosticSeverity::Error => errors += 1,
            DiagnosticSeverity::Warning => warnings += 1,
            DiagnosticSeverity::Info => infos += 1,
            DiagnosticSeverity::Hint => hints += 1,
        }
    }
    (errors, warnings, infos, hints)
}

/// Whether `diagnostic` passes `filter` (severity + text substring).
pub fn passes_filter((path, diag): &(PathBuf, EngineDiagnostic), filter: &ProblemsFilter) -> bool {
    match filter.severity {
        SeverityFilter::All => {}
        SeverityFilter::Errors => {
            if diag.severity != DiagnosticSeverity::Error {
                return false;
            }
        }
        SeverityFilter::Warnings => {
            if diag.severity != DiagnosticSeverity::Warning {
                return false;
            }
        }
        SeverityFilter::Info => {
            if diag.severity != DiagnosticSeverity::Info {
                return false;
            }
        }
    }
    if !filter.text.is_empty() {
        let q = filter.text.to_lowercase();
        let haystack = format!(
            "{} {} {}",
            path.to_string_lossy(),
            diag.message,
            diag.source.as_deref().unwrap_or("")
        )
        .to_lowercase();
        if !haystack.contains(&q) {
            return false;
        }
    }
    true
}

/// Filter `items` by severity + text, preserving input order.
pub fn filter_diagnostics(
    items: &[(PathBuf, EngineDiagnostic)],
    filter: &ProblemsFilter,
) -> Vec<(PathBuf, EngineDiagnostic)> {
    items
        .iter()
        .filter(|item| passes_filter(item, filter))
        .cloned()
        .collect()
}

/// Filter `items` then group them by file path, preserving first-seen path
/// order. Diagnostics within a group keep their input order.
pub fn group_by_file(
    items: &[(PathBuf, EngineDiagnostic)],
    filter: &ProblemsFilter,
) -> Vec<ProblemGroup> {
    let filtered = filter_diagnostics(items, filter);
    let mut groups: Vec<ProblemGroup> = Vec::new();
    let mut index: std::collections::HashMap<PathBuf, usize> = std::collections::HashMap::new();
    for (path, diag) in filtered {
        if let Some(&gi) = index.get(&path) {
            groups[gi].diagnostics.push(diag);
        } else {
            let gi = groups.len();
            index.insert(path.clone(), gi);
            groups.push(ProblemGroup {
                path,
                diagnostics: vec![diag],
            });
        }
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::path::PathBuf;

    fn make_diag(severity: DiagnosticSeverity, message: &str, source: &str) -> EngineDiagnostic {
        EngineDiagnostic {
            line: 0,
            start_col: 0,
            end_col: 0,
            severity,
            message: message.to_string(),
            source: Some(source.to_string()),
        }
    }

    fn items() -> Vec<(PathBuf, EngineDiagnostic)> {
        vec![
            (
                PathBuf::from("src/main.rs"),
                make_diag(DiagnosticSeverity::Error, "unused variable", "rustc"),
            ),
            (
                PathBuf::from("src/main.rs"),
                make_diag(DiagnosticSeverity::Warning, "dead code", "rustc"),
            ),
            (
                PathBuf::from("src/lib.rs"),
                make_diag(DiagnosticSeverity::Error, "type mismatch", "rustc"),
            ),
            (
                PathBuf::from("src/lib.rs"),
                make_diag(DiagnosticSeverity::Info, "unused import", "rustc"),
            ),
            (
                PathBuf::from("crates/utf8_テスト.rs"),
                make_diag(DiagnosticSeverity::Hint, "hint message", "meow"),
            ),
        ]
    }

    #[test]
    fn counts_by_severity_counts_mixed_severities() {
        let items = items();
        let (errors, warnings, infos, hints) = counts_by_severity(&items);
        assert_eq!(errors, 2);
        assert_eq!(warnings, 1);
        assert_eq!(infos, 1);
        assert_eq!(hints, 1);
    }

    #[test]
    fn counts_by_severity_on_empty_list() {
        let (errors, warnings, infos, hints) = counts_by_severity(&[]);
        assert_eq!((errors, warnings, infos, hints), (0, 0, 0, 0));
    }

    #[test]
    fn filter_diagnostics_filters_by_severity() {
        let items = items();
        let errors: Vec<_> = filter_diagnostics(
            &items,
            &ProblemsFilter {
                severity: SeverityFilter::Errors,
                text: String::new(),
            },
        );
        assert_eq!(errors.len(), 2);
        assert!(
            errors
                .iter()
                .all(|(_, d)| d.severity == DiagnosticSeverity::Error)
        );

        let warnings: Vec<_> = filter_diagnostics(
            &items,
            &ProblemsFilter {
                severity: SeverityFilter::Warnings,
                text: String::new(),
            },
        );
        assert_eq!(warnings.len(), 1);
    }

    #[test]
    fn filter_diagnostics_filters_by_text_case_insensitive() {
        let items = items();
        let filtered: Vec<_> = filter_diagnostics(
            &items,
            &ProblemsFilter {
                severity: SeverityFilter::All,
                text: "TYPE MISMATCH".to_string(),
            },
        );
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].0, PathBuf::from("src/lib.rs"));

        let none: Vec<_> = filter_diagnostics(
            &items,
            &ProblemsFilter {
                severity: SeverityFilter::All,
                text: "zzz_nope".to_string(),
            },
        );
        assert!(none.is_empty());
    }

    #[test]
    fn filter_diagnostics_matches_utf8_paths() {
        let items = items();
        let filtered: Vec<_> = filter_diagnostics(
            &items,
            &ProblemsFilter {
                severity: SeverityFilter::All,
                text: "テスト".to_string(),
            },
        );
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].0, PathBuf::from("crates/utf8_テスト.rs"));
    }

    #[test]
    fn group_by_file_groups_and_preserves_order() {
        let items = items();
        let filter = ProblemsFilter::default();
        let groups = group_by_file(&items, &filter);
        assert_eq!(groups.len(), 3);
        assert_eq!(groups[0].path, PathBuf::from("src/main.rs"));
        assert_eq!(groups[0].diagnostics.len(), 2);
        assert_eq!(groups[1].path, PathBuf::from("src/lib.rs"));
        assert_eq!(groups[1].diagnostics.len(), 2);
        assert_eq!(groups[2].path, PathBuf::from("crates/utf8_テスト.rs"));
        assert_eq!(groups[2].diagnostics.len(), 1);
    }

    #[test]
    fn group_by_file_empty_list() {
        let groups = group_by_file(&[], &ProblemsFilter::default());
        assert!(groups.is_empty());
    }
}
