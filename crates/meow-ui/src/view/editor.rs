pub(crate) use crate::view::view_mouse_math::CanvasHitBox;
use crate::{
    activity_rail,
    canvas::canvas_cache::ShapedLineCache,
    focus_stack::FocusStack,
    luna::state::LunaUiState,
    minimap::MinimapCache,
    preview::PreviewState,
    syntax_cache::SyntaxCache,
    theme::{Theme, ThemeEngine},
};
use gpui::{Context, FocusHandle, ScrollHandle, UniformListScrollHandle, Window};
use meow_core::Position;
use meow_engine::{
    EditorSession, luna::LunaEngine, luna::MultiAgentCoordinator, palette::PaletteRegistry,
    workspace::Workspace,
};
use meow_lsp::manager::LspManager;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::rc::Rc;

pub struct EditorView {
    pub(crate) session: EditorSession,
    pub(crate) theme: Theme,
    pub(crate) theme_engine: ThemeEngine,
    pub focus_handle: FocusHandle,
    pub(crate) focused: bool,
    pub(crate) focus_stack: FocusStack,
    pub(crate) trim_trailing_whitespace: bool,
    pub(crate) workspace_watcher: Option<meow_engine::WorkspaceWatcher>,
    pub(crate) watcher_rx: Option<std::sync::mpsc::Receiver<meow_engine::WatchEvent>>,
    pub(crate) cell_w: f32,
    pub(crate) cell_h: f32,
    pub(crate) screen_rows: usize,
    pub(crate) canvas_width: f32,
    pub(crate) viewport_w: f32,
    pub(crate) viewport_h: f32,
    pub(crate) canvas_hitbox: Rc<Cell<CanvasHitBox>>,
    pub(crate) secondary_canvas_hitbox: Rc<Cell<CanvasHitBox>>,
    pub(crate) sticky_header_lines: Vec<usize>,
    pub(crate) sticky_header_h: f32,
    pub(crate) syntax_cache: SyntaxCache,
    pub(crate) shaped_line_cache: ShapedLineCache,
    pub(crate) last_clipboard_write: Option<String>,
    pub(crate) minimap_cache: MinimapCache,
    #[expect(clippy::type_complexity)]
    pub(crate) cell_metrics_cache: Option<((u32, String, u32), (f32, f32))>,
    pub(crate) grep_generation: u64,
    pub(crate) line_height: f32,
    pub(crate) theme_picker_open: bool,
    pub(crate) theme_picker_selected: usize,
    pub(crate) theme_picker_filter: String,
    pub(crate) explorer_scroll_handle: UniformListScrollHandle,
    pub(crate) explorer_panel: crate::explorer::ExplorerPanelState,
    pub(crate) grep_scroll_handle: ScrollHandle,
    pub(crate) palette_scroll_handle: ScrollHandle,
    pub(crate) theme_picker_scroll_handle: ScrollHandle,
    pub(crate) settings_open: bool,
    pub(crate) health_open: bool,
    pub(crate) settings_selected: usize,
    pub(crate) settings_theme_preview: String,
    pub(crate) settings_scroll_handle: ScrollHandle,
    pub(crate) settings_tab_size: usize,
    pub(crate) settings_expand_tab: bool,
    pub(crate) settings_format_on_save: bool,
    pub(crate) settings_sticky_scroll: bool,
    pub(crate) settings_fim_enabled: bool,
    pub(crate) settings_lsp: Vec<(String, bool)>,
    pub(crate) file_picker_scroll_handle: ScrollHandle,
    pub(crate) keybindings_scroll_handle: ScrollHandle,
    pub(crate) preview_scroll_handle: ScrollHandle,
    pub(crate) explorer_g_pending: bool,
    pub(crate) font_size: f32,
    pub(crate) mouse_drag_start: Option<Position>,
    pub(crate) last_click_time: Option<std::time::Instant>,
    pub(crate) last_click_pos: Option<Position>,
    pub(crate) is_grep_searching: bool,
    pub(crate) split_drag_origin: Option<f32>,
    pub(crate) hovered_split_resizer: bool,
    pub(crate) split_resizer_x: f32,
    pub(crate) dragging_sidebar: bool,
    pub(crate) sidebar_drag_origin_x: f32,
    pub(crate) sidebar_drag_origin_w: f32,
    pub(crate) sidebar_width: f32,
    pub(crate) palette_open: bool,
    pub(crate) palette_selected: usize,
    pub(crate) palette_filter: String,
    pub(crate) problems_filter: crate::problems_panel::ProblemsFilter,
    pub(crate) palette: PaletteRegistry,
    pub(crate) custom_keymaps: Vec<meow_core::Keymap>,
    pub(crate) user_keymaps: Vec<meow_engine::keymap_user::UserBinding>,
    pub(crate) keymap_conflicts: Vec<(String, String)>,
    pub(crate) state_store: meow_engine::state_store::StateStore,
    pub(crate) git_status: meow_engine::git_status::GitStatus,
    pub(crate) git_gutter: crate::view::view_git_gutter::GitGutterState,
    pub(crate) symbol_picker: crate::overlays::overlays_symbols::SymbolPickerState,
    pub(crate) ws_symbol_picker: crate::overlays::overlays_ws_symbols::WsSymbolPickerState,
    pub(crate) recent_picker: crate::overlays::overlays_recent::RecentPickerState,
    pub(crate) recent_projects_picker:
        crate::overlays::overlays_recent_projects::RecentProjectsPickerState,
    pub(crate) runner: crate::runner_state::RunnerState,
    pub(crate) branch_picker: crate::overlays::overlays_branches::BranchPickerState,
    pub(crate) snippet_picker: crate::overlays::overlays_snippets::SnippetPickerState,
    pub(crate) snippet_session: Option<crate::snippet_session::SnippetSession>,
    pub(crate) compare_diff: Option<CompareDiff>,
    pub(crate) git_sidebar: crate::git_sidebar_state::GitSidebarState,
    pub(crate) toast_manager: crate::toast::ToastManager,
    pub(crate) preview_state: Option<PreviewState>,
    pub(crate) markdown_cache: crate::markdown_cache::MarkdownCache,
    pub(crate) image_dimensions_cache: HashMap<std::path::PathBuf, (f32, f32)>,
    pub(crate) image_dimensions_pending: HashSet<std::path::PathBuf>,
    pub(crate) hovered_rail: Option<activity_rail::RailDest>,
    pub(crate) hovered_sidebar_btn: Option<&'static str>,
    pub(crate) luna: LunaEngine,
    pub(crate) luna_ui: LunaUiState,
    pub(crate) luna_coordinator: MultiAgentCoordinator,
    pub(crate) lsp: LspManager,
    pub(crate) doc_versions: HashMap<PathBuf, i32>,
    pub(crate) find_replace_open: bool,
    pub(crate) find_replace_focus: bool,
    pub(crate) find_replace: meow_engine::find_replace::FindReplaceState,
    pub(crate) split: crate::split_state::SplitState,
    pub(crate) grep_replace_open: bool,
    pub(crate) grep_replace_query: String,
    pub(crate) grep_replace_focused: bool,
    pub(crate) project_search: crate::project_search_ui::state::ProjectSearchState,
    pub(crate) folds: crate::view::view_folds::FoldViewState,
    pub(crate) jump_list: meow_engine::jump_list::JumpList,
    pub(crate) jump_marks: std::collections::HashMap<(std::path::PathBuf, char), Position>,
    pub(crate) mark_pending: Option<bool>,
    pub(crate) keybindings_open: bool,
    pub(crate) keybindings_filter: String,
    pub(crate) keybindings_selected: usize,
    pub(crate) git_blame_info: Option<meow_engine::git_blame::BlameInfo>,
    pub(crate) git_hunk_popover_open: bool,
    pub(crate) git_hunk_lines: Vec<String>,
    pub(crate) zen: crate::view::view_zen::ZenState,
    pub(crate) show_breadcrumbs: bool,
    pub(crate) indent_style: meow_core::indent_detection::IndentStyle,
    pub(crate) rulers: Vec<usize>,
    pub(crate) inlay_hints:
        std::collections::HashMap<std::path::PathBuf, Vec<meow_lsp::types::LspInlayHint>>,
    pub(crate) settings_inlay_hints: bool,
    pub(crate) prompt_history: meow_core::prompt_history::PromptHistory,
    pub(crate) outline_filter: String,
    pub(crate) outline_filter_focused: bool,
    pub(crate) outline_scroll: ScrollHandle,
    pub(crate) show_word_occurrences: bool,
    pub(crate) perf_hud: crate::perf_hud::PerfHud,
    pub(crate) goto_line_input: Option<String>,
    pub(crate) ex_suggest_idx: usize,
    pub(crate) tab_context_menu: Option<crate::tabs::tab_context_menu::TabContextMenuState>,
}

#[derive(Debug, Clone)]
pub(crate) struct CompareDiff {
    pub(crate) title: String,
    pub(crate) diff: String,
}

impl EditorView {
    pub(crate) fn handle_search_key(
        &mut self,
        keystroke: &gpui::Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        crate::project_search_ui::keys::handle_search_key(self, keystroke, window, cx)
    }
}

impl EditorView {
    pub fn new(
        workspace: Workspace,
        theme: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
        should_restore_session: bool,
    ) -> Self {
        crate::view::view_startup::build_editor_view(
            workspace,
            theme,
            window,
            cx,
            should_restore_session,
        )
    }
}

pub(crate) use crate::view::view_snapshot::BufferSnapshot;
