//! Settings command definitions for the Command Palette.

pub const SETTINGS_COMMANDS: &[(&str, &str, &str, Option<&str>)] = &[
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
        "setting.git-blame-inline",
        "Settings: Toggle Inline Git Blame",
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
];
