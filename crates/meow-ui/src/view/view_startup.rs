//! Construction and post-construction startup initialization for
//! [`EditorView`](crate::view::EditorView).
//!
//! Extracts view field initialization and startup steps from `view.rs` so
//! `view.rs` stays under the 250 LOC target.

use crate::canvas::canvas_cache::ShapedLineCache;
use crate::focus_stack::FocusStack;
use crate::luna::state::LunaUiState;
use crate::minimap::MinimapCache;
use crate::syntax_cache::SyntaxCache;
use crate::theme::{Theme, ThemeEngine};
use crate::view::{CanvasHitBox, EditorView};
use crate::view_settings::lsp::default_settings_lsp;
use gpui::{Context, ScrollHandle, UniformListScrollHandle, Window};
use meow_engine::{
    EditorSession, luna::LunaEngine, luna::MultiAgentCoordinator, palette::PaletteRegistry,
    workspace::Workspace,
};
use meow_lsp::manager::LspManager;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Construct and initialize [`EditorView`].
pub(crate) fn build_editor_view(
    workspace: Workspace,
    theme: Theme,
    window: &mut Window,
    cx: &mut Context<EditorView>,
    should_restore_session: bool,
) -> EditorView {
    let focus_handle = cx.focus_handle();
    if std::env::var_os("MEOW_QA_APP_ID").is_none() {
        cx.activate(true);
    }
    let code_font = theme.code_font.clone();
    let mut view = EditorView {
        session: EditorSession::new(workspace),
        theme,
        theme_engine: {
            let mut engine = ThemeEngine::new();
            engine.set_code_font(code_font);
            engine
        },
        focus_handle,
        focused: false,
        focus_stack: FocusStack::new(),
        trim_trailing_whitespace: true,
        workspace_watcher: None,
        watcher_rx: None,
        cell_w: 8.0,
        cell_h: 16.0,
        screen_rows: 30,
        canvas_width: 800.0,
        viewport_w: 800.0,
        viewport_h: 600.0,
        canvas_hitbox: Rc::new(Cell::new(CanvasHitBox::default())),
        secondary_canvas_hitbox: Rc::new(Cell::new(CanvasHitBox::default())),
        sticky_header_lines: Vec::new(),
        sticky_header_h: 0.0,
        syntax_cache: SyntaxCache::new(),
        shaped_line_cache: ShapedLineCache::new(),
        last_clipboard_write: None,
        minimap_cache: MinimapCache::default(),
        cell_metrics_cache: None,
        grep_generation: 0,
        line_height: 1.5,
        theme_picker_open: false,
        theme_picker_selected: 0,
        theme_picker_filter: String::new(),
        explorer_scroll_handle: UniformListScrollHandle::new(),
        explorer_panel: crate::explorer::ExplorerPanelState::new(),
        grep_scroll_handle: ScrollHandle::new(),
        palette_scroll_handle: ScrollHandle::new(),
        theme_picker_scroll_handle: ScrollHandle::new(),
        settings_open: false,
        health_open: false,
        settings_selected: 0,
        settings_theme_preview: String::new(),
        settings_scroll_handle: ScrollHandle::new(),
        settings_tab_size: 4,
        settings_expand_tab: true,
        settings_format_on_save: true,
        settings_sticky_scroll: true,
        settings_fim_enabled: false,
        settings_lsp: default_settings_lsp(),
        file_picker_scroll_handle: ScrollHandle::new(),
        keybindings_scroll_handle: ScrollHandle::new(),
        preview_scroll_handle: ScrollHandle::new(),
        explorer_g_pending: false,
        font_size: 14.0,
        mouse_drag_start: None,
        last_click_time: None,
        last_click_pos: None,
        is_grep_searching: false,
        split_drag_origin: None,
        hovered_split_resizer: false,
        split_resizer_x: 0.0,
        dragging_sidebar: false,
        sidebar_drag_origin_x: 0.0,
        sidebar_drag_origin_w: 248.0,
        sidebar_width: 248.0,
        palette_open: false,
        palette_selected: 0,
        palette_filter: String::new(),
        problems_filter: crate::problems_panel::ProblemsFilter::default(),
        palette: PaletteRegistry::default(),
        custom_keymaps: Vec::new(),
        user_keymaps: Vec::new(),
        keymap_conflicts: Vec::new(),
        state_store: meow_engine::state_store::StateStore::load(),
        git_status: meow_engine::git_status::GitStatus::default(),
        git_gutter: crate::view::view_git_gutter::GitGutterState::new(),
        symbol_picker: crate::overlays::overlays_symbols::SymbolPickerState::default(),
        ws_symbol_picker: crate::overlays::overlays_ws_symbols::WsSymbolPickerState::default(),
        recent_picker: crate::overlays::overlays_recent::RecentPickerState::default(),
        recent_projects_picker:
            crate::overlays::overlays_recent_projects::RecentProjectsPickerState::default(),
        runner: crate::runner_state::RunnerState::new(),
        branch_picker: crate::overlays::overlays_branches::BranchPickerState::default(),
        snippet_picker: crate::overlays::overlays_snippets::SnippetPickerState::default(),
        snippet_session: None,
        compare_diff: None,
        git_sidebar: crate::git_sidebar_state::GitSidebarState::new(),
        toast_manager: crate::toast::ToastManager::default(),
        preview_state: None,
        markdown_cache: crate::markdown_cache::MarkdownCache::new(),
        image_dimensions_cache: HashMap::new(),
        image_dimensions_pending: HashSet::new(),
        hovered_rail: None,
        hovered_sidebar_btn: None,
        luna: LunaEngine::new(),
        luna_ui: LunaUiState::new(),
        luna_coordinator: MultiAgentCoordinator::new(),
        lsp: LspManager::new(None),
        doc_versions: HashMap::new(),
        find_replace_open: false,
        find_replace_focus: false,
        find_replace: meow_engine::find_replace::FindReplaceState::new(),
        split: crate::split_state::SplitState::new(),
        grep_replace_open: false,
        grep_replace_query: String::new(),
        grep_replace_focused: false,
        project_search: crate::project_search_ui::state::ProjectSearchState::default(),
        folds: crate::view::view_folds::FoldViewState::new(),
        jump_list: meow_engine::jump_list::JumpList::default(),
        jump_marks: std::collections::HashMap::new(),
        mark_pending: None,
        keybindings_open: false,
        keybindings_filter: String::new(),
        keybindings_selected: 0,
        git_blame_info: None,
        git_hunk_popover_open: false,
        git_hunk_lines: Vec::new(),
        zen: crate::view::view_zen::ZenState::default(),
        show_breadcrumbs: true,
        indent_style: meow_core::indent_detection::IndentStyle::default(),
        rulers: vec![100],
        inlay_hints: std::collections::HashMap::new(),
        settings_inlay_hints: true,
        prompt_history: crate::view::view_startup::default_prompt_history(),
        outline_filter: String::new(),
        outline_filter_focused: false,
        outline_scroll: ScrollHandle::new(),
        show_word_occurrences: false,
        perf_hud: crate::perf_hud::PerfHud::new(),
        goto_line_input: None,
        ex_suggest_idx: 0,
        tab_context_menu: None,
    };
    view.init_startup(window, cx, should_restore_session);
    view
}

fn default_prompt_history() -> meow_core::prompt_history::PromptHistory {
    meow_core::prompt_history::PromptHistory::default()
}

impl EditorView {
    /// Run all post-construction startup steps: record the workspace root and
    /// recent workspace, apply config, handle QA actions, refresh git status,
    /// load keymaps, focus the window, init LSP, and restore the session.
    pub(crate) fn init_startup(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
        should_restore_session: bool,
    ) {
        if let Some(root) = self.session.workspace.root_dir.as_deref() {
            self.state_store.record_workspace(root);
        }
        if std::env::var("MEOW_QA_ACTION").is_err()
            && let Some(root) = self.session.workspace.root_dir.as_deref()
        {
            let _ = meow_engine::recent_workspaces::record_recent(root);
        }
        if let Some(buf) = self.session.workspace.active_buffer()
            && let Some(path) = buf.path.as_deref()
            && let Some(explorer) = self.session.explorer.as_mut()
        {
            explorer.reveal_path(path);
            self.state_store.record_file_open(path);
        }
        self.reload_config_quiet(cx);
        self.load_user_keymaps();
        self.apply_qa_action(cx);
        self.maybe_start_qa_demo(cx);
        self.schedule_qa_repaint_pulses(cx);
        self.reconcile_focus_stack();
        self.refresh_git_status(cx);
        self.load_keymaps(cx);
        window.focus(&self.focus_handle);
        cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                window.focus(&this.focus_handle);
                this.focused = true;
                if this.session.check_active_buffer_external_changes() {
                    cx.notify();
                }
                if this.session.check_all_buffers_external_changes() > 0 {
                    cx.notify();
                }
            }
        })
        .detach();
        cx.notify();
        self.lsp_init(cx);
        self.lsp_open_active_document();
        if should_restore_session {
            self.restore_workspace_session_if_empty(cx);
        }
        if let Some(root) = self.session.workspace.root_dir.clone() {
            self.luna_ui.rules_source =
                meow_engine::luna::load_project_rules(&root).map(|r| r.source_rel);
            self.start_workspace_watcher(&root);
        }
    }

    /// Emit post-map repaint pulses during headless/QA runs so unfocused
    /// Wayland surfaces always commit fresh buffers after initial configure.
    fn schedule_qa_repaint_pulses(&self, cx: &mut Context<Self>) {
        if std::env::var_os("MEOW_QA_ACTION").is_none()
            && std::env::var_os("MEOW_QA_APP_ID").is_none()
            && std::env::var_os("MEOW_QA_DEMO_SCENE").is_none()
        {
            return;
        }
        cx.spawn(async move |this, cx| {
            for delay_ms in [250_u64, 500, 900, 1400, 2000, 2800, 3800] {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(delay_ms))
                    .await;
                let Some(view) = this.upgrade() else {
                    return;
                };
                if view.update(cx, |_, cx| cx.notify()).is_err() {
                    return;
                }
            }
        })
        .detach();
    }
}
