//! `palette_execute` — Command Palette command dispatch.
//!
//! Extracted from [`crate::view_palette`] so that file stays under the LOC
//! cap. Each arm handles one built-in command id (see
//! `crate::palette_cmds::BUILTIN_COMMANDS`).

use crate::luna::composer_context::reload_buffer_at;
use crate::runner_state::BottomDrawerTab;
use crate::view::EditorView;
use gpui::Context;

/// Execute the palette command with the given `id`, closing the palette first.
pub(crate) fn palette_execute(view: &mut EditorView, id: &str, cx: &mut Context<EditorView>) {
    view.palette_close(cx);

    // Git and Luna commands are handled in view_palette_actions_git.rs.
    if view.palette_execute_git(id, cx) {
        return;
    }
    if view.palette_execute_git_stash_branch(id, cx) {
        return;
    }
    if view.palette_execute_theme(id, cx) {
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
        "file.open-folder" => {
            view.open_folder_dialog(cx);
        }
        "markdown.toggle-preview" => {
            view.cycle_preview_mode(cx);
        }
        "luna.toggle-dock" => {
            crate::luna::toggle_luna(view);
        }
        "git.switch-branch" => {
            view.open_branch_picker(cx);
        }
        "git.stash-push" => {
            let root = view.session.workspace.root_dir.clone().unwrap_or_default();
            match meow_engine::git_branches::git_stash_push(&root, None) {
                Ok(msg) => view.session.workspace.set_status(msg),
                Err(e) => view.session.workspace.set_status(e),
            }
            cx.notify();
        }
        "git.stash-pop" => {
            let root = view.session.workspace.root_dir.clone().unwrap_or_default();
            match meow_engine::git_branches::git_stash_pop(&root) {
                Ok(msg) => view.session.workspace.set_status(msg),
                Err(e) => view.session.workspace.set_status(e),
            }
            cx.notify();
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
        "view.toggle-zen" => {
            crate::view_palette_actions_view::handle_view_command(view, cx, "view.toggle-zen");
        }
        "view.toggle-breadcrumbs" => {
            crate::view_palette_actions_view::handle_view_command(
                view,
                cx,
                "view.toggle-breadcrumbs",
            );
        }
        "view.toggle-column-ruler" => {
            crate::view_palette_actions_view::handle_view_command(
                view,
                cx,
                "view.toggle-column-ruler",
            );
        }
        "view.toggle-word-occurrences" | "view.toggle-outline" => {
            crate::view_palette_actions_view::handle_view_command(view, cx, id);
        }
        "config.open-global" => {
            crate::view_palette_actions_view::handle_config_command(view, cx, "config.open-global");
        }
        "config.init-workspace" => {
            crate::view_palette_actions_view::handle_config_command(
                view,
                cx,
                "config.init-workspace",
            );
        }
        "config.reload" => {
            crate::view_palette_actions_view::handle_config_command(view, cx, "config.reload");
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
        "edit.sort-lines"
        | "edit.insert-snippet"
        | "edit.convert-indent-spaces-4"
        | "edit.convert-indent-spaces-2"
        | "edit.convert-indent-tabs"
        | "edit.transform-snake"
        | "edit.transform-camel"
        | "edit.transform-pascal"
        | "edit.transform-upper-case"
        | "edit.transform-kebab"
        | "edit.deduplicate-lines" => {
            crate::view_palette_transforms::handle_edit_command(view, id, cx);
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
        "view.goto-line" => {
            view.open_goto_line(cx);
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
            crate::view_palette_actions_view::handle_help_command(view, cx, "help.tutor");
        }
        "help.quick-reference" => {
            crate::view_palette_actions_view::handle_help_command(view, cx, "help.quick-reference");
        }
        _ => {}
    }
}
