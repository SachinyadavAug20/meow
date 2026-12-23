//! `palette_execute` — Command Palette command dispatch.
//!
//! Extracted from [`crate::view_palette`] so that file stays under the LOC
//! cap. Each arm handles one built-in command id (see
//! `crate::palette_cmds::BUILTIN_COMMANDS`).

use crate::luna::composer_context::reload_buffer_at;
use crate::runner_state::BottomDrawerTab;
use crate::view::EditorView;
use gpui::Context;
use meow_core::{Buffer, Mode, Position};

/// Execute the palette command with the given `id`, closing the palette first.
pub(crate) fn palette_execute(view: &mut EditorView, id: &str, cx: &mut Context<EditorView>) {
    view.palette_close(cx);

    // Git and Luna commands are handled in view_palette_actions_git.rs.
    if view.palette_execute_git(id, cx) {
        return;
    }
    if view.palette_execute_luna(id, cx) {
        return;
    }

    let ws = &mut view.session.workspace;
    match id {
        "theme.select" => {
            view.theme_picker_open(cx);
        }
        "file.open-file" => {
            view.open_file_picker(cx);
        }
        "markdown.toggle-preview" => {
            view.cycle_preview_mode(cx);
        }
        "luna.toggle-dock" => {
            crate::luna::toggle_luna(view);
        }
        "luna.inline-edit" => {
            view.luna_ui.inline_edit_open = true;
            view.luna_ui.inline_edit_input.clear();
            cx.notify();
        }
        "luna.toggle-mode" => {
            view.luna.luna_mode = match view.luna.luna_mode {
                meow_engine::luna::LunaMode::Controlled => meow_engine::luna::LunaMode::DirectChat,
                meow_engine::luna::LunaMode::DirectChat => meow_engine::luna::LunaMode::Controlled,
            };
            ws.set_status(format!(
                "Luna mode switched to {}",
                match view.luna.luna_mode {
                    meow_engine::luna::LunaMode::Controlled => "Controlled",
                    meow_engine::luna::LunaMode::DirectChat => "Direct Chat",
                }
            ));
            cx.notify();
        }
        "luna.open-history" => {
            view.luna_ui.luna_open = true;
            view.luna_ui.history_open = true;
            view.luna_ui.saved_sessions = view.luna.list_saved_sessions();
            cx.notify();
        }
        "luna.reindex-rag" => {
            crate::luna::rag_worker::spawn_rag_reindex(view, cx);
        }
        "luna.undo-last-edit" => {
            match view.luna.undo_last_edit() {
                Ok(path) => {
                    reload_buffer_at(view, cx, &path);
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("file")
                        .to_string();
                    view.session
                        .workspace
                        .set_status(format!("Luna undid last edit to {name}"));
                }
                Err(_) => {
                    view.session
                        .workspace
                        .set_status("No Luna edits to undo".to_string());
                }
            }
            cx.notify();
        }
        id if id.starts_with("theme.accent.") => {
            let accent_name = id.strip_prefix("theme.accent.").unwrap();
            let accent = match accent_name {
                "default" => None,
                "blue" => Some(0x0969da),
                "lavender" => Some(0x8250df),
                "mauve" => Some(0xc4a7e7),
                "green" => Some(0x1a7f37),
                "peach" => Some(0xe0af68),
                "pink" => Some(0xf7768e),
                "teal" => Some(0x2a9d8f),
                _ => None,
            };
            if let Some(a) = accent {
                view.theme_engine
                    .apply_overrides(crate::theme::ThemeOverrides {
                        accent: Some(a),
                        cursor: None,
                        selection: None,
                    });
            } else {
                // Default: clear override (revert to theme's built-in accent).
                view.theme_engine
                    .apply_overrides(crate::theme::ThemeOverrides {
                        accent: None,
                        cursor: None,
                        selection: None,
                    });
            }
            view.theme = view.theme_engine.current_theme().clone();
            cx.notify();
        }
        id if id.starts_with("theme.") => {
            let theme_id = id.strip_prefix("theme.").unwrap();
            if theme_id == "auto" {
                // Follow the system preference.
                let kind = if view.theme_engine.system_is_light {
                    meow_core::theme::ThemeKind::Light
                } else {
                    meow_core::theme::ThemeKind::Dark
                };
                view.theme_engine.switch_to_kind(kind);
            } else {
                view.theme_engine.switch(theme_id);
            }
            view.theme = view.theme_engine.current_theme().clone();
            cx.notify();
        }
        "setting.soft-wrap" => {
            ws.wrap = !ws.wrap;
            cx.notify();
        }
        "setting.line-numbers" => {
            ws.number = !ws.number;
            cx.notify();
        }
        "setting.relative-line-numbers" => {
            ws.toggle_relative_numbers();
            cx.notify();
        }
        "setting.minimap" => {
            ws.minimap = !ws.minimap;
            cx.notify();
        }
        "setting.ignore-case" => {
            ws.ignorecase = !ws.ignorecase;
            cx.notify();
        }
        "setting.font-increase" => {
            view.set_font_size(view.font_size + 1.0, cx);
        }
        "setting.font-decrease" => {
            view.set_font_size(view.font_size - 1.0, cx);
        }
        "setting.font-reset" => {
            view.set_font_size(14.0, cx);
        }
        "config.open-global" => {
            view.open_config_file(meow_engine::config::global_config_path(), cx);
        }
        "config.init-workspace" => {
            view.init_workspace_config(cx);
        }
        "config.reload" => {
            view.reload_config(cx);
        }
        "file.find-files" => {
            view.open_file_picker(cx);
        }
        "file.reopen-closed-tab" => {
            view.reopen_closed_tab(cx);
        }
        "file.cycle-tab-next" => {
            view.cycle_tab(1, cx);
        }
        "file.cycle-tab-prev" => {
            view.cycle_tab(-1, cx);
        }
        "file.close-other-tabs" => {
            view.close_other_tabs(cx);
        }
        "file.close-saved-tabs" => {
            view.close_saved_tabs(cx);
        }
        "search.live-grep" => {
            view.open_live_grep(cx);
        }
        "search.replace-workspace" => {
            view.session.workspace.home_screen = false;
            view.session.vim.mode = meow_core::Mode::LiveGrep;
            view.grep_replace_open = true;
            view.grep_replace_focused = true;
            view.grep_replace_query.clear();
            if view.session.grep.is_none() {
                let root_dir = view
                    .session
                    .workspace
                    .root_dir
                    .as_deref()
                    .unwrap_or(std::path::Path::new(""));
                view.session.grep = Some(meow_engine::grep::LiveGrep::new(root_dir));
            }
            cx.notify();
        }
        "explorer.toggle" => {
            view.toggle_sidebar(cx);
        }
        "explorer.collapse-all" => {
            view.explorer_collapse_all(cx);
        }
        "buffer.new-file" => {
            view.new_scratch(cx);
        }
        "buffer.close-tab" => {
            view.close_buffer(cx);
        }
        "edit.toggle-line-comment" => {
            crate::view_comments::toggle_line_comment(view, cx);
        }
        "edit.sort-lines" => {
            view.sort_selection_lines(cx);
        }
        "symbols.go-to-symbol" => {
            view.symbol_picker.open = true;
            view.symbol_picker.query.clear();
            view.symbol_picker.selected = 0;
            view.symbol_picker.items = view
                .get_buffer()
                .map(|buf| {
                    let text: String = (0..buf.line_count())
                        .filter_map(|l| buf.line_str(l))
                        .collect::<Vec<_>>()
                        .join("\n");
                    meow_core::symbols::extract_symbols(&text, buf.language)
                })
                .unwrap_or_default();
            cx.notify();
        }
        "symbols.go-to-symbol-workspace" => {
            view.open_ws_symbol_picker(cx);
        }
        "view.toggle-vertical-split" => {
            let current_idx = view.session.workspace.active_buffer;
            let buffer_count = view.session.workspace.buffers.len();
            view.split.toggle(current_idx, buffer_count);
            cx.notify();
        }
        "view.toggle-problems-panel" => {
            view.runner.open = true;
            view.runner.tab = BottomDrawerTab::Problems;
            cx.notify();
        }
        "workspace.open-recent" => {
            view.open_recent_picker(cx);
        }
        "view.toggle-todos" => {
            view.runner.open = true;
            view.runner.tab = BottomDrawerTab::Todos;
            cx.notify();
        }
        "view.toggle-git-sidebar" => {
            view.git_sidebar.open = !view.git_sidebar.open;
            if view.git_sidebar.open {
                view.refresh_git_snapshot(cx);
            }
            cx.notify();
        }
        "help.tutor" => {
            view.open_tutor_buffer(cx);
        }
        "help.quick-reference" => {
            ws.home_screen = false;
            if let Some(idx) = ws.buffers.iter().position(|b| b.title() == "Help") {
                ws.active_buffer = idx;
            } else {
                let mut buf = Buffer::empty();
                buf.display_title = Some("Help".to_string());
                buf.insert_str(
                    Position::origin(),
                    include_str!("../../../crates/meow-engine/help.txt"),
                );
                buf.dirty = false;
                ws.buffers.push(buf);
                ws.active_buffer = ws.buffers.len() - 1;
            }
            view.session.vim.mode = Mode::Normal;
            cx.notify();
        }
        _ => {}
    }
}
