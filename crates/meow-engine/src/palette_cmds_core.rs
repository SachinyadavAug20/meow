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
    (
        "git.switch-branch",
        "Git: Switch Branch (Ctrl+Shift+B)",
        "Git",
        Some("Ctrl+Shift+B"),
    ),
    ("git.stash-push", "Git: Stash Changes", "Git", None),
    ("git.stash-pop", "Git: Pop Stash", "Git", None),
    ("edit.sort-lines", "Edit: Sort Lines (:sort)", "Edit", None),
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
        "view.toggle-zen",
        "View: Toggle Zen Mode (F11)",
        "View",
        Some("F11"),
    ),
    (
        "view.toggle-column-ruler",
        "View: Toggle Column Ruler (80/100/120)",
        "View",
        None,
    ),
    (
        "view.toggle-breadcrumbs",
        "View: Toggle Breadcrumbs",
        "View",
        None,
    ),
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
