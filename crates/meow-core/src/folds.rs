//! Pure-Rust code folding for meow-core.
//!
//! Detects foldable ranges in a document (brace blocks `{ ... }` and
//! indentation blocks for Python/YAML/Markdown) and tracks which ranges are
//! collapsed. Zero dependencies beyond `meow-core`.

use std::collections::HashSet;

/// A foldable range: `[start_line, end_line)` where `end_line > start_line`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FoldRange {
    /// First line of the foldable region (inclusive).
    pub start_line: usize,
    /// Last line of the foldable region (exclusive).
    pub end_line: usize,
}

/// Fold state: set of collapsed fold start lines.
#[derive(Debug, Clone, Default)]
pub struct FoldState {
    /// Lines whose fold range is currently collapsed.
    pub collapsed: HashSet<usize>,
}

/// Compute fold ranges for a document given as an array of line strings.
///
/// Uses two detectors:
/// 1. Brace blocks: `{ ... }` — tracks brace depth across lines, treating a
///    line as a fold start if it opens a brace block that closes on a later
///    line. Skips lines that are entirely inside string literals or comments
///    conservatively (simple heuristic).
/// 2. Indentation blocks: a line with strictly more-indented children spanning
///    >= 2 lines (Python/YAML/Markdown style).
///
/// Returns ranges sorted by start_line, non-overlapping (brace blocks take
/// priority over indentation).
pub fn compute_fold_ranges(lines: &[&str]) -> Vec<FoldRange> {
    if lines.is_empty() {
        return Vec::new();
    }

    let mut brace_ranges: Vec<FoldRange> = Vec::new();
    let mut indent_ranges: Vec<FoldRange> = Vec::new();

    // ---- Brace block detection ----
    // Stack of (open_line, brace_depth_at_open).
    let mut depth: i32 = 0;
    // Stack of brace start lines for nested block support (LIFO).
    let mut brace_start_stack: Vec<usize> = Vec::new();

    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with('#') {
            continue;
        }
        // Count braces on this line (very conservative: ignore braces inside
        // quotes by skipping quoted regions).
        let mut in_single_quote = false;
        let mut in_double_quote = false;

        for ch in line.chars() {
            match ch {
                '\'' if !in_double_quote => in_single_quote = !in_single_quote,
                '"' if !in_single_quote => in_double_quote = !in_double_quote,
                '{' if !in_single_quote && !in_double_quote => {
                    brace_start_stack.push(i);
                    depth += 1;
                }
                #[expect(clippy::collapsible_if)]
                '}' if !in_single_quote && !in_double_quote => {
                    depth -= 1;
                    if let Some(start) = brace_start_stack.pop() {
                        if i > start {
                            brace_ranges.push(FoldRange {
                                start_line: start,
                                end_line: i + 1,
                            });
                        }
                    }
                }
                _ => {}
            }
        }

        if depth == 0 {
            brace_start_stack.clear();
        }
    }

    // ---- Indentation block detection ----
    // A line starts an indent block if it has children indented more than it,
    // spanning >= 2 lines.
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.trim().is_empty() {
            i += 1;
            continue;
        }
        let indent = line.chars().take_while(|c| c.is_whitespace()).count();
        let mut j = i + 1;
        while j < lines.len() {
            let child = lines[j];
            if child.trim().is_empty() {
                j += 1;
                continue;
            }
            let child_indent = child.chars().take_while(|c| c.is_whitespace()).count();
            if child_indent > indent {
                j += 1;
            } else {
                break;
            }
        }
        if j - i >= 2 {
            // At least 1 child line indented under the header.
            indent_ranges.push(FoldRange {
                start_line: i,
                end_line: j,
            });
        }
        i = j.max(i + 1);
    }

    // Merge: brace ranges take priority; indent ranges are added only if they
    // don't overlap brace ranges.
    let mut result: Vec<FoldRange> = brace_ranges;
    for ir in indent_ranges {
        let overlaps = result
            .iter()
            .any(|br| br.start_line < ir.end_line && ir.start_line < br.end_line);
        if !overlaps {
            result.push(ir);
        }
    }
    result.sort_by_key(|r| r.start_line);
    result
}
