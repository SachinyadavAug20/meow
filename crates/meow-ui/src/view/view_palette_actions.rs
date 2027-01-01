//! `palette_execute` — Command Palette command dispatch.
//!
//! Extracted from [`crate::view::view_palette`] so that file stays under the LOC
//! cap. Each arm handles one built-in command id (see
//! `crate::palette_cmds::BUILTIN_COMMANDS`).
use crate::runner_state::BottomDrawerTab;
use crate::view::EditorView;
use crate::view::view_compare_diff::handle_diff_commands;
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
    if handle_diff_commands(view, cx, id) {
        return;
    }
    let ws = &mut view.session.workspace;
    match id {
        "theme.select" => {
            view.theme_picker_open(cx);
        }
        "settings.open" => {
            crate::view_settings::open_settings(view, cx);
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
            crate::view::view_palette_actions_view::handle_view_command(
                view,
                cx,
                "view.toggle-zen",
            );
        }
        "view.toggle-breadcrumbs" => {
            crate::view::view_palette_actions_view::handle_view_command(
                view,
                cx,
                "view.toggle-breadcrumbs",
            );
        }
        "view.toggle-column-ruler" => {
            crate::view::view_palette_actions_view::handle_view_command(
                view,
                cx,
                "view.toggle-column-ruler",
            );
        }
        "view.toggle-word-occurrences" | "view.toggle-outline" => {
            crate::view::view_palette_actions_view::handle_view_command(view, cx, id);
        }
        "view.toggle-word-wrap" => {
            crate::view::view_palette_actions_view::handle_view_command(view, cx, id);
        }
        "view.toggle-sticky-scroll" => {
            view.settings_sticky_scroll = !view.settings_sticky_scroll;
            cx.notify();
        }
        "tasks.run-task" => {
            view.runner.open = true;
            view.runner.tab = BottomDrawerTab::Runner;
            view.focus_stack
                .focus_pane(crate::focus_stack::UiLayer::CommandRunner);
            cx.notify();
        }
        "config.open-global" => {
            crate::view::view_palette_actions_view::handle_config_command(
                view,
                cx,
                "config.open-global",
            );
        }
        "config.init-workspace" => {
            crate::view::view_palette_actions_view::handle_config_command(
                view,
                cx,
                "config.init-workspace",
            );
        }
        "config.reload" => {
            crate::view::view_palette_actions_view::handle_config_command(
                view,
                cx,
                "config.reload",
            );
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
        "file.save-as" | "tab.close-other-tabs" | "tab.close-all-saved-tabs" => {
            view.execute_custom_command(id, cx);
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
            view.focus_stack.push(crate::focus_stack::UiLayer::Modal(
                crate::focus_stack::ModalKind::LiveGrep,
            ));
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
            crate::view::view_comments::toggle_line_comment(view, cx);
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
            crate::view::view_palette_transforms::handle_edit_command(view, id, cx);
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
            view.focus_stack.push(crate::focus_stack::UiLayer::Modal(
                crate::focus_stack::ModalKind::Symbols,
            ));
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
            if view.split.enabled {
                view.focus_secondary_pane();
            } else {
                view.focus_editor_pane();
            }
            cx.notify();
        }
        "view.toggle-problems-panel" => {
            view.runner.open = true;
            view.runner.tab = BottomDrawerTab::Problems;
            view.focus_stack
                .focus_pane(crate::focus_stack::UiLayer::ProblemsDrawer);
            cx.notify();
        }
        "workspace.open-recent" => {
            view.open_recent_picker(cx);
        }
        "view.toggle-todos" => {
            view.runner.open = true;
            view.runner.tab = BottomDrawerTab::Todos;
            view.focus_stack
                .focus_pane(crate::focus_stack::UiLayer::ProblemsDrawer);
            cx.notify();
        }
        "view.toggle-git-sidebar" => {
            view.git_sidebar.open = !view.git_sidebar.open;
            if view.git_sidebar.open {
                view.session.workspace.sidebar_open = false;
                view.session.workspace.outline_open = false;
                view.focus_git_commit(cx);
                view.refresh_git_snapshot(cx);
            } else {
                view.focus_editor_pane();
                view.reconcile_focus_stack();
            }
            cx.notify();
        }
        "help.tutor" => {
            crate::view::view_palette_actions_view::handle_help_command(view, cx, "help.tutor");
        }
        "help.quick-reference" => {
            crate::view::view_palette_actions_view::handle_help_command(
                view,
                cx,
                "help.quick-reference",
            );
        }
        "keymap.open" | "keymap.reload" => {
            let _ = view.handle_keymap_command(id, cx);
        }
        "view.toggle-perf-hud" => {
            view.perf_hud.enabled = !view.perf_hud.enabled;
            view.show_toast(
                format!(
                    "Performance HUD {}",
                    if view.perf_hud.enabled { "on" } else { "off" }
                ),
                cx,
            );
        }
        _ => {}
    }
}
