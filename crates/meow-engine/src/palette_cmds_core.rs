//! Core daily command definitions for the Command Palette.
//!
//! These come FIRST (before Theme entries) so they appear at the top of the
//! default unfiltered Command Palette.

pub const CORE_COMMANDS: &[(&str, &str, &str, Option<&str>)] = &[
    (
        "file.reopen-closed-tab",
        "File: Reopen Closed Tab (Ctrl+Shift+T)",
        "File",
        Some("Ctrl+Shift+T"),
    ),
    (
        "file.cycle-tab-next",
        "File: Next Tab (Ctrl+Tab)",
        "File",
        Some("Ctrl+Tab"),
    ),
    (
        "file.cycle-tab-prev",
        "File: Previous Tab (Ctrl+Shift+Tab)",
        "File",
        Some("Ctrl+Shift+Tab"),
    ),
    (
        "file.close-other-tabs",
        "File: Close Other Tabs",
        "File",
        None,
    ),
    (
        "file.close-saved-tabs",
        "File: Close Saved Tabs",
        "File",
        None,
    ),
    ("file.open-file", "File: Open File", "File", Some("Ctrl+P")),
    (
        "search.live-grep",
        "Search: Live Grep",
        "Search",
        Some("Ctrl+Shift+F"),
    ),
    (
        "search.replace-workspace",
        "Search: Replace in Workspace (Ctrl+Shift+H)",
        "Search",
        Some("Ctrl+Shift+H"),
    ),
    (
        "explorer.toggle",
        "View: Toggle Explorer",
        "View",
        Some("Ctrl+F"),
    ),
    (
        "markdown.toggle-preview",
        "View: Toggle Markdown Preview",
        "View",
        Some("Ctrl+Shift+V"),
    ),
    (
        "luna.toggle-dock",
        "Luna: Toggle AI Dock",
        "Luna",
        Some("Ctrl+L"),
    ),
    ("edit.sort-lines", "Edit: Sort Lines (:sort)", "Edit", None),
    (
        "symbols.go-to-symbol-workspace",
        "Go to Symbol in Workspace (Ctrl+T)",
        "Navigation",
        Some("Ctrl+T"),
    ),
    (
        "luna.inline-edit",
        "Luna: Inline Edit Selection (Ctrl+K)",
        "Luna",
        Some("Ctrl+K"),
    ),
    (
        "luna.toggle-mode",
        "Luna: Toggle Controlled / Direct Chat",
        "Luna",
        None,
    ),
    (
        "luna.open-history",
        "Luna: Open Session History",
        "Luna",
        None,
    ),
    (
        "luna.reindex-rag",
        "Luna: Re-index Workspace RAG",
        "Luna",
        None,
    ),
    ("luna.undo-last-edit", "Luna: Undo Last Edit", "Luna", None),
    (
        "luna.export-markdown",
        "Luna: Export Chat as Markdown",
        "Luna",
        None,
    ),
    (
        "theme.select",
        "Theme: Select Color Theme...",
        "Theme",
        Some("Ctrl+K T"),
    ),
];
