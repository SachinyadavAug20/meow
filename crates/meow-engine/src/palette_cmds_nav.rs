//! Navigation & Workspace command definitions for the Command Palette.

pub const NAV_COMMANDS: &[(&str, &str, &str, Option<&str>)] = &[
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
        "edit.toggle-line-comment",
        "Edit: Toggle Line Comment (Ctrl+/)",
        "Edit",
        Some("Ctrl+/"),
    ),
    (
        "symbols.go-to-symbol",
        "Go to Symbol in File (Ctrl+Shift+O)",
        "Navigation",
        Some("Ctrl+Shift+O"),
    ),
    (
        "view.toggle-vertical-split",
        "View: Toggle Vertical Split (Ctrl\\)",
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
        "workspace.open-recent",
        "Workspace: Open Recent (Ctrl+Shift+R)",
        "Workspace",
        Some("Ctrl+Shift+R"),
    ),
    (
        "view.toggle-todos",
        "View: Open Workspace TODOs",
        "View",
        None,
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
    (
        "help.keyboard-shortcuts",
        "Help: Keyboard Shortcuts (F1)",
        "Navigation",
        None,
    ),
];
