pub mod config;
pub mod explorer;
pub mod explorer_cmd;
pub mod explorer_tree;
pub mod git_status;
pub mod grep;
pub mod ignore;
pub mod luna;
pub mod palette;
pub mod palette_cmds;
pub mod session;
pub mod session_commands;
pub mod session_commands_file;
pub mod session_dialog;
pub mod session_insert;
pub mod session_modes;
pub mod session_quit;
pub mod session_viewport;
pub mod state_store;
pub mod syntax;
pub mod vim;
pub mod workspace;
pub mod workspace_closed_tabs;
pub mod workspace_commands;
pub mod workspace_commands_cmd;
pub mod workspace_commands_cmd2;
pub mod workspace_edits;
pub mod workspace_edits_cmd;
pub mod workspace_find_cmd;
pub mod workspace_git;
pub mod workspace_index;
pub mod workspace_insert_commands;
pub mod workspace_line_ops;
pub mod workspace_line_put;
pub mod workspace_number;
pub mod workspace_root;
pub mod workspace_scroll;
pub mod workspace_search;
pub mod workspace_tree;
pub mod workspace_viewport;

pub use session::{EditorSession, SessionOutcome};
pub use vim::VimEngine;
pub use workspace::{FileEntry, Workspace};
pub use workspace_index::WorkspaceIndex;

/// Full, unabridged Neovim Tutor (Lessons 0–7 + summaries), embedded at
/// compile time. Used by the UI to open a dedicated `Tutor` buffer.
pub const NVIM_TUTOR_TEXT: &str = include_str!("../assets/nvim_tutor.txt");
