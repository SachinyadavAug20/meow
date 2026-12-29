//! Keybindings reference data.
//!
//! All Meow shortcuts, grouped by category. Extracted from
//! `overlays_keybindings.rs` to stay under the 300 LOC cap.

/// One shortcut entry: `(category, keybinding, description)`.
pub(crate) type Keybind = (&'static str, &'static str, &'static str);

/// All Meow V1–V3.9 shortcuts, grouped by category.
pub(crate) const KEYBINDINGS: &[Keybind] = &[
    ("Navigation", "Ctrl+P", "Quick Open / fuzzy file finder"),
    ("Navigation", "Ctrl+Shift+O", "Go to Symbol in File"),
    (
        "Navigation",
        "Ctrl+Tab / Ctrl+Shift+Tab",
        "Next / previous buffer tab",
    ),
    (
        "Navigation",
        "Ctrl+Shift+T",
        "Reopen most recently closed tab",
    ),
    ("Navigation", "Ctrl+T", "Go to Symbol in Workspace"),
    ("Navigation", "Alt+1..9", "Switch to tab 1..9"),
    ("Navigation", "gd", "Go to Definition"),
    ("Navigation", "Ctrl+O / Ctrl+I", "Jump list back / forward"),
    ("Navigation", "Alt+G", "Go to Line / Column modal"),
    ("Navigation", "m<a-z> / '<a-z>", "Set / jump to buffer mark"),
    ("Navigation", "gb / gp", "Git blame line / preview hunk"),
    // --- Editing ---
    ("Editing", "Ctrl+/", "Toggle line comment (language-aware)"),
    (
        "Editing",
        "gcc / gc",
        "Comment current line / range (Visual)",
    ),
    ("Editing", "Ctrl+D", "Duplicate line / cursor down"),
    ("Editing", "Alt+Up / Alt+Down", "Move line up / down"),
    ("Editing", "Shift+Alt+Down", "Duplicate line down"),
    ("Editing", ":sort", "Sort selected lines lexicographically"),
    (
        "Editing",
        "Ctrl+= / Ctrl+- / Ctrl+0",
        "Font zoom in / out / reset",
    ),
    ("Editing", "Ctrl+H", "Find & Replace overlay"),
    (
        "Editing",
        "za / zc / zo / zM / zR",
        "Fold toggle / close / open / all / all-open",
    ),
    (
        "Editing",
        "Insert Snippet",
        "Insert code snippet from palette",
    ),
    // --- Search ---
    ("Search", "Ctrl+Shift+F", "Live Grep"),
    ("Search", "Ctrl+Shift+H", "Replace in Workspace"),
    ("Search", "K", "LSP hover documentation"),
    ("Search", "]d / [d", "Next / previous diagnostic"),
    ("Search", "]c / [c", "Next / previous git hunk"),
    ("Search", "grn", "LSP symbol rename"),
    // --- Git ---
    ("Git", "Ctrl+Shift+G", "Open Source Control sidebar"),
    ("Git", "Ctrl+Shift+B", "Switch branch (bottom picker)"),
    ("Git", "gb", "Blame current line (status bar)"),
    ("Git", "gp", "Preview inline hunk diff popover"),
    // --- LSP ---
    ("LSP", "gd", "Go to Definition"),
    ("LSP", "K", "Hover documentation"),
    ("LSP", "]d / [d", "Diagnostics navigation"),
    ("LSP", "grn", "Symbol rename"),
    // --- Luna AI ---
    ("Luna AI", "Ctrl+L", "Toggle AI dock"),
    ("Luna AI", "Ctrl+K", "Inline edit selection"),
    ("Luna AI", "Ctrl+Enter", "Accept pending diff"),
    ("Luna AI", "/clear", "Start a new Luna session"),
    ("Luna AI", "/compact", "Fold older conversation messages"),
    ("Luna AI", "/fix", "Fix active diagnostics in this file"),
    ("Luna AI", "/review", "Review workspace diff with Luna"),
    (
        "Luna AI",
        "/test",
        "Run `cargo test --lib` in Command Runner",
    ),
    (
        "Luna AI",
        "@file",
        "Fuzzy file-mention picker (context pill)",
    ),
    // --- Panels ---
    ("Panels", "Ctrl+`", "Toggle Command Runner drawer"),
    ("Panels", "Ctrl+Shift+M", "Toggle Problems panel"),
    ("Panels", "Ctrl+F", "Toggle Explorer sidebar"),
    ("Panels", "Alt+O", "Toggle Outline sidebar panel"),
    ("Panels", "Ctrl+\\", "Toggle vertical split"),
    ("Panels", "F11", "Toggle Zen Mode (distraction-free)"),
    ("Panels", "F1", "This keybindings sheet"),
    (
        "View",
        "View: Toggle Breadcrumbs",
        "Show/hide the breadcrumbs bar",
    ),
    (
        "View",
        "View: Toggle Word Wrap",
        "Show/hide soft line wrapping (Alt+Z)",
    ),
    (
        "View",
        "Alt+R",
        "Toggle column ruler (80 / 100 / 120 / off)",
    ),
];
