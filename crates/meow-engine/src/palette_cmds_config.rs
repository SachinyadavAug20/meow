//! Config command definitions for the Command Palette.

pub const CONFIG_COMMANDS: &[(&str, &str, &str, Option<&str>)] = &[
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
];
