//! `meow-luna` GPUI UI: right-side dock panel, message stream, and composer.
//!
//! Depends on `meow-core` (data model) + `meow-engine` (LunaEngine) + `gpui`.
//! Mirrors meow's exact design language: Midnight surfaces, Mint `#A6F0C6`
//! accent, Off-white `#F1F4F8` foreground, 1px `border_subtle`, 10px panels.

pub mod agents_panel;
pub mod agents_panel_lock_table;
pub mod agents_panel_max_parallel;
pub mod agents_panel_workers;
pub mod composer;
pub mod composer_context;
pub mod composer_input;
pub mod composer_input_render;
pub mod composer_pills;
pub mod composer_retry;
pub mod composer_rules;
pub mod composer_send_stop;
pub mod diff_helpers;
pub mod diff_hunks;
pub mod diff_review;
pub mod dock;
pub mod dock_empty_state;
pub mod dock_error_banner;
pub mod dock_footer;
pub mod dock_header;
pub mod dock_header_pills;
pub mod dock_modified;
pub mod dock_plan;
pub mod dock_plan_nodes;
pub mod dock_plan_status;
pub mod dock_questions;
pub mod dock_stream;
pub mod dock_tab_bar;
pub mod dock_tabs;
pub mod dock_tokens;
pub mod dock_tool_traces;
pub mod dock_tool_traces_list;
pub mod git_diff;
pub mod history_drawer;
pub mod human_panel;
pub mod input_editing;
pub mod input_editing_cursor;
pub mod input_editing_cursor_tests;
pub mod input_editing_tests;
pub mod luna_question_input;
pub mod media_gallery;
pub mod media_panel;
pub mod mention_picker;
pub mod message;
pub mod message_markdown;
pub mod message_markdown_code;
pub mod message_markdown_lists;
pub mod message_markdown_render;
pub mod message_markdown_tables;
pub mod message_thinking;
pub mod proxy_panel;
pub mod rag_worker;
pub mod reply_drafter_ui;
pub mod settings_panel;
pub mod settings_panel_fields;
pub mod settings_panel_provider;
pub mod settings_panel_save;
pub mod skills_list;
pub mod skills_marketplace;
pub mod skills_panel;
pub mod slash_commands;
pub mod state;
pub mod voice_profile;

pub(crate) use dock::{render_luna_dock, toggle_luna};
