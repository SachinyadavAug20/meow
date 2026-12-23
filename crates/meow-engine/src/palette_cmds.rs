/// Built-in command definitions for the Command Palette.
///
/// Each entry is `(id, title, category, shortcut)`.
///
/// Core daily commands come FIRST (before Theme entries) so they appear at the
/// top of the default unfiltered Command Palette.
pub const BUILTIN_COMMANDS: &[(&str, &str, &str, Option<&str>)] = &[
    // --- Core Daily Commands (shown first in the unfiltered palette) ---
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
    // --- Theme ---
    (
        "theme.catppuccin-mocha",
        "Theme: Catppuccin Mocha",
        "Theme",
        None,
    ),
    ("theme.one-dark-pro", "Theme: One Dark Pro", "Theme", None),
    ("theme.dracula", "Theme: Dracula", "Theme", None),
    (
        "theme.tokyo-night-storm",
        "Theme: Tokyo Night Storm",
        "Theme",
        None,
    ),
    ("theme.github-dark", "Theme: GitHub Dark", "Theme", None),
    ("theme.nord", "Theme: Nord", "Theme", None),
    ("theme.gruvbox-dark", "Theme: Gruvbox Dark", "Theme", None),
    (
        "theme.rose-pine-moon",
        "Theme: Rosé Pine Moon",
        "Theme",
        None,
    ),
    ("theme.github-light", "Theme: GitHub Light", "Theme", None),
    (
        "theme.solarized-light",
        "Theme: Solarized Light",
        "Theme",
        None,
    ),
    ("theme.auto", "Theme: Auto (Follow System)", "Theme", None),
    // --- Accent color overrides ---
    (
        "theme.accent.default",
        "Theme: Accent — Default",
        "Theme",
        None,
    ),
    ("theme.accent.blue", "Theme: Accent — Blue", "Theme", None),
    (
        "theme.accent.lavender",
        "Theme: Accent — Lavender",
        "Theme",
        None,
    ),
    ("theme.accent.mauve", "Theme: Accent — Mauve", "Theme", None),
    ("theme.accent.green", "Theme: Accent — Green", "Theme", None),
    ("theme.accent.peach", "Theme: Accent — Peach", "Theme", None),
    ("theme.accent.pink", "Theme: Accent — Pink", "Theme", None),
    ("theme.accent.teal", "Theme: Accent — Teal", "Theme", None),
    // --- Settings (live toggles) ---
    (
        "setting.soft-wrap",
        "Settings: Toggle Soft Wrap",
        "Settings",
        None,
    ),
    (
        "setting.line-numbers",
        "Settings: Toggle Line Numbers",
        "Settings",
        None,
    ),
    (
        "setting.relative-line-numbers",
        "Settings: Toggle Relative Line Numbers",
        "Settings",
        None,
    ),
    (
        "setting.minimap",
        "Settings: Toggle Minimap",
        "Settings",
        None,
    ),
    (
        "setting.ignore-case",
        "Settings: Toggle Ignore Case",
        "Settings",
        None,
    ),
    (
        "setting.font-increase",
        "Settings: Font Size Increase",
        "Settings",
        Some("Ctrl+="),
    ),
    (
        "setting.font-decrease",
        "Settings: Font Size Decrease",
        "Settings",
        Some("Ctrl+-"),
    ),
    (
        "setting.font-reset",
        "Settings: Font Size Reset",
        "Settings",
        Some("Ctrl+0"),
    ),
    // --- Config (`.meow/` ecosystem) ---
    (
        "config.open-global",
        "Config: Open Global Config",
        "Config",
        None,
    ),
    (
        "config.init-workspace",
        "Config: Init Workspace .meow/config.toml",
        "Config",
        None,
    ),
    (
        "config.reload",
        "Config: Reload Configuration",
        "Config",
        None,
    ),
    // --- Navigation & Workspace ---
    (
        "file.find-files",
        "File: Find Files",
        "Navigation",
        Some("<Space>ff"),
    ),
    (
        "file.reopen-closed-tab",
        "File: Reopen Closed Tab",
        "Navigation",
        Some("Ctrl+Shift+T"),
    ),
    (
        "file.save-as",
        "File: Save As...",
        "File",
        Some("Ctrl+Shift+S"),
    ),
    (
        "tab.close-other-tabs",
        "Tab: Close Other Tabs",
        "Navigation",
        None,
    ),
    (
        "tab.close-all-saved-tabs",
        "Tab: Close All Saved Tabs",
        "Navigation",
        None,
    ),
    (
        "explorer.collapse-all",
        "Explorer: Collapse All Folders",
        "Navigation",
        None,
    ),
    ("buffer.new-file", "Buffer: New File", "Navigation", None),
    (
        "buffer.close-tab",
        "Buffer: Close Current Tab",
        "Navigation",
        None,
    ),
    (
        "symbols.go-to-symbol",
        "Go to Symbol in File (Ctrl+Shift+O)",
        "Navigation",
        Some("Ctrl+Shift+O"),
    ),
    (
        "view.toggle-vertical-split",
        "View: Toggle Vertical Split (Ctrl+\\)",
        "View",
        Some("Ctrl+\\\\"),
    ),
    (
        "view.toggle-problems-panel",
        "View: Toggle Problems Panel (Ctrl+Shift+M)",
        "View",
        Some("Ctrl+Shift+M"),
    ),
    (
        "view.toggle-git-sidebar",
        "Git: Open Source Control (Ctrl+Shift+G)",
        "Git",
        Some("Ctrl+Shift+G"),
    ),
    (
        "git.blame-line",
        "Git: Blame Current Line (gb)",
        "Git",
        None,
    ),
    (
        "git.preview-hunk",
        "Git: Preview Hunk at Cursor (gp)",
        "Git",
        None,
    ),
    ("help.tutor", "Help: Open Neovim Tutor", "Navigation", None),
    (
        "help.quick-reference",
        "Help: Open Quick Reference (:help)",
        "Navigation",
        None,
    ),
];
