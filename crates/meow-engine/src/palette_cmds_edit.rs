//! Edit command definitions for the Command Palette.

pub const EDIT_COMMANDS: &[(&str, &str, &str, Option<&str>)] = &[
    ("edit.sort-lines", "Edit: Sort Lines (:sort)", "Edit", None),
    (
        "edit.sort-lines-descending",
        "Edit: Sort Lines Descending",
        "Edit",
        None,
    ),
    (
        "edit.trim-trailing-whitespace",
        "Edit: Trim Trailing Whitespace",
        "Edit",
        None,
    ),
    ("edit.insert-snippet", "Edit: Insert Snippet", "Edit", None),
    (
        "edit.convert-indent-spaces-4",
        "Edit: Convert Indentation to Spaces (4)",
        "Edit",
        None,
    ),
    (
        "edit.convert-indent-spaces-2",
        "Edit: Convert Indentation to Spaces (2)",
        "Edit",
        None,
    ),
    (
        "edit.convert-indent-tabs",
        "Edit: Convert Indentation to Tabs",
        "Edit",
        None,
    ),
    (
        "edit.transform-snake",
        "Edit: Transform to snake_case",
        "Edit",
        None,
    ),
    (
        "edit.transform-camel",
        "Edit: Transform to camelCase",
        "Edit",
        None,
    ),
    (
        "edit.transform-pascal",
        "Edit: Transform to PascalCase",
        "Edit",
        None,
    ),
    (
        "edit.transform-upper-case",
        "Edit: Transform to UPPER_CASE",
        "Edit",
        None,
    ),
    (
        "edit.transform-kebab",
        "Edit: Transform to kebab-case",
        "Edit",
        None,
    ),
    (
        "edit.transform-lower-case",
        "Edit: Transform to lowercase",
        "Edit",
        None,
    ),
    (
        "edit.pretty-print-json",
        "Edit: Pretty-Print JSON",
        "Edit",
        None,
    ),
    ("edit.minify-json", "Edit: Minify JSON", "Edit", None),
    (
        "edit.deduplicate-lines",
        "Edit: Deduplicate Lines",
        "Edit",
        None,
    ),
];
