//! Built-in command definitions for the Command Palette.
//!
//! Commands are organized by category in separate modules
//! (`palette_cmds_core`, `palette_cmds_theme`, etc.) and composed here.

use crate::palette_cmds_config::CONFIG_COMMANDS;
use crate::palette_cmds_core::CORE_COMMANDS;
use crate::palette_cmds_edit::EDIT_COMMANDS;
use crate::palette_cmds_nav::NAV_COMMANDS;
use crate::palette_cmds_settings::SETTINGS_COMMANDS;
use crate::palette_cmds_theme::THEME_COMMANDS;

/// All built-in commands, ordered by category.
pub fn builtin_commands() -> Vec<(
    &'static str,
    &'static str,
    &'static str,
    Option<&'static str>,
)> {
    CORE_COMMANDS
        .iter()
        .chain(EDIT_COMMANDS.iter())
        .chain(THEME_COMMANDS.iter())
        .chain(SETTINGS_COMMANDS.iter())
        .chain(CONFIG_COMMANDS.iter())
        .chain(NAV_COMMANDS.iter())
        .copied()
        .collect()
}
