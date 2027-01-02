//! View and config palette command handlers.
//!
//! Extracted from [`crate::view::view_palette_actions`] to keep that file under the
//! LOC cap.

use crate::view::EditorView;
use gpui::Context;
use meow_core::{Buffer, Mode, Position};

/// Handle `view.*` palette commands.
pub(crate) fn handle_view_command(view: &mut EditorView, cx: &mut Context<EditorView>, id: &str) {
    match id {
        "view.toggle-zen" => {
            view.toggle_zen_mode(cx);
        }
        "view.toggle-breadcrumbs" => {
            view.show_breadcrumbs = !view.show_breadcrumbs;
            cx.notify();
        }
        "view.toggle-column-ruler" => {
            // Cycle the active ruler set: off → [80] → [100] → [120] → off.
            view.rulers = match view.rulers.as_slice() {
                [] => vec![80],
                [80] => vec![100],
                [100] => vec![120],
                [120] => vec![],
                _ => vec![100],
            };
            cx.notify();
        }
        "view.toggle-outline" => {
            view.toggle_outline(cx);
        }
        "view.toggle-word-occurrences" => {
            view.nav_ui.show_word_occurrences = !view.nav_ui.show_word_occurrences;
            cx.notify();
        }
        "view.toggle-word-wrap" => {
            let ws = &mut view.session.workspace;
            ws.wrap = !ws.wrap;
            cx.notify();
        }
        _ => {}
    }
}

/// Handle `config.*` palette commands.
pub(crate) fn handle_config_command(view: &mut EditorView, cx: &mut Context<EditorView>, id: &str) {
    match id {
        "config.open-global" => {
            view.open_config_file(meow_engine::config::global_config_path(), cx);
        }
        "config.init-workspace" => {
            view.init_workspace_config(cx);
        }
        "config.reload" => {
            view.reload_config(cx);
        }
        _ => {}
    }
}

/// Handle `help.*` palette commands.
pub(crate) fn handle_help_command(view: &mut EditorView, cx: &mut Context<EditorView>, id: &str) {
    match id {
        "help.tutor" => {
            view.open_tutor_buffer(cx);
        }
        "help.keyboard-shortcuts" => {
            crate::overlays::overlays_keybindings::open_keybindings_sheet(view, cx);
        }
        "help.quick-reference" => {
            let ws = &mut view.session.workspace;
            ws.home_screen = false;
            if let Some(idx) = ws.buffers.iter().position(|b| b.title() == "Help") {
                ws.active_buffer = idx;
            } else {
                let mut buf = Buffer::empty();
                buf.display_title = Some("Help".to_string());
                buf.insert_str(
                    Position::origin(),
                    include_str!("../../../../crates/meow-engine/help.txt"),
                );
                buf.dirty = false;
                ws.buffers.push(buf);
                ws.active_buffer = ws.buffers.len() - 1;
            }
            view.session.vim.mode = Mode::Normal;
            cx.notify();
        }
        "help.system-health" => {
            view.health_open = true;
            cx.notify();
        }
        _ => {}
    }
}
