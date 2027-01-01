/// Exact painted canvas hit box (origin + size + gutter), synced from the
/// canvas paint pass every frame. Mouse hit-testing reads this instead of a
/// stale origin (which was hardcoded to 0.0). Defined in
/// [`crate::view::view_mouse_math::CanvasHitBox`] and re-exported here so
/// `canvas`/`canvas_editor` can import it via `crate::view::CanvasHitBox`.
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
    /// Single source of truth for active UI layer & keyboard focus routing.
    pub(crate) focus_stack: FocusStack,
    pub(crate) trim_trailing_whitespace: bool,
    pub(crate) workspace_watcher: Option<meow_engine::WorkspaceWatcher>,
    pub(crate) watcher_rx: Option<std::sync::mpsc::Receiver<meow_engine::WatchEvent>>,
    pub(crate) cell_w: f32,
    pub(crate) cell_h: f32,
    pub(crate) screen_rows: usize,
    pub(crate) canvas_width: f32,
    /// Live viewport width from `window.bounds()`, refreshed every render so
    /// responsive layout and modal clamping never go stale after a resize.
    pub(crate) viewport_w: f32,
    /// Live viewport height from `window.bounds()`, refreshed every render.
    pub(crate) viewport_h: f32,
    /// Exact painted canvas hit box (origin + size + gutter), synced from the
    /// canvas paint pass every frame.
    pub(crate) canvas_hitbox: Rc<Cell<CanvasHitBox>>,
    /// Exact painted canvas hit box for the secondary split pane.
    pub(crate) secondary_canvas_hitbox: Rc<Cell<CanvasHitBox>>,
    /// Buffer line of each pinned sticky-scroll header, outermost-first, in
    /// sync with the rendered strip so mouse clicks map to the right line.
    pub(crate) sticky_header_lines: Vec<usize>,
    /// Height of the sticky-scroll header strip (pinned rows * line_height),
    /// synced from the canvas paint pass so hit-testing can subtract it.
    pub(crate) sticky_header_h: f32,
    pub(crate) syntax_cache: SyntaxCache,
    pub(crate) shaped_line_cache: ShapedLineCache,
    pub(crate) last_clipboard_write: Option<String>,
    pub(crate) minimap_cache: MinimapCache,
    #[expect(clippy::type_complexity)]
    pub(crate) cell_metrics_cache: Option<((u32, String, u32), (f32, f32))>,
    pub(crate) grep_generation: u64,
    pub(crate) line_height: f32,
    /// Theme picker modal state.
    pub(crate) theme_picker_open: bool,
    pub(crate) theme_picker_selected: usize,
    pub(crate) theme_picker_filter: String,
    /// Scroll handle for the explorer sidebar.
    pub(crate) explorer_scroll_handle: UniformListScrollHandle,
    /// Wave 4 explorer panel UI state (filter, header, context menu).
    pub(crate) explorer_panel: crate::explorer::ExplorerPanelState,
    pub(crate) grep_scroll_handle: ScrollHandle,
    pub(crate) palette_scroll_handle: ScrollHandle,
    pub(crate) theme_picker_scroll_handle: ScrollHandle,
    /// Settings modal state.
    pub(crate) settings_open: bool,
    /// Index of the selected settings section row.
    pub(crate) settings_selected: usize,
    /// Live-previewed theme id while the settings modal is open.
    pub(crate) settings_theme_preview: String,
    pub(crate) settings_scroll_handle: ScrollHandle,
    /// Working copy of the tab size edited in the Settings modal (saved on
    /// close). Bound to `[editor] tab_size`.
    pub(crate) settings_tab_size: usize,
    /// Working copy of "expand tabs" edited in the Settings modal.
    pub(crate) settings_expand_tab: bool,
    /// Working copy of "format on save" edited in the Settings modal.
    pub(crate) settings_format_on_save: bool,
    /// Working copy of "sticky scroll" edited in the Settings modal.
    pub(crate) settings_sticky_scroll: bool,
    /// Working copy of "AI inline completions (FIM)" edited in the Settings
    /// modal (opt-in, default off).
    pub(crate) settings_fim_enabled: bool,
    /// Per-language LSP enabled working copy edited in the Settings modal
    /// (language_id, enabled). Initialized with all known servers enabled.
    pub(crate) settings_lsp: Vec<(String, bool)>,
    pub(crate) file_picker_scroll_handle: ScrollHandle,
    pub(crate) keybindings_scroll_handle: ScrollHandle,
    /// Scroll handle for the active preview viewport.
    pub(crate) preview_scroll_handle: ScrollHandle,
    /// Pending `g` prefix for explorer `gg` (go-to-top) navigation.
    pub(crate) explorer_g_pending: bool,
    /// Dynamic font size in px.
    pub(crate) font_size: f32,
    /// Mouse drag anchor, or `None` when no drag is active.
    pub(crate) mouse_drag_start: Option<Position>,
    /// Timestamp of the last left-click, used for double-click detection.
    pub(crate) last_click_time: Option<std::time::Instant>,
    /// Position of the last left-click (buffer column/line).
    pub(crate) last_click_pos: Option<Position>,
    /// `true` while a debounced live-grep search task is in flight.
    pub(crate) is_grep_searching: bool,
    /// Split-pane drag origin: the `split_ratio` when a resize drag began,
    /// or `None` when no split resize is in progress.
    pub(crate) split_drag_origin: Option<f32>,
    /// Whether the mouse is currently over the split resizer sash.
    pub(crate) hovered_split_resizer: bool,
    /// Screen x-coordinate of the split resizer sash (set during render so
    /// drag deltas can be computed in screen space).
    pub(crate) split_resizer_x: f32,
    /// Whether the left sidebar resizer sash is currently being dragged.
    pub(crate) dragging_sidebar: bool,
    /// Screen x where the sidebar drag began.
    pub(crate) sidebar_drag_origin_x: f32,
    /// Sidebar width when the drag began.
    pub(crate) sidebar_drag_origin_w: f32,
    /// Current left sidebar width, clamped to [180.0, 480.0] via the resizer.
    pub(crate) sidebar_width: f32,
    /// Command Palette modal state.
    pub(crate) palette_open: bool,
    pub(crate) palette_selected: usize,
    pub(crate) palette_filter: String,
    /// Problems drawer severity + text filter state.
    pub(crate) problems_filter: crate::problems_panel::ProblemsFilter,
    /// Built-in Command Palette command registry.
    pub(crate) palette: PaletteRegistry,
    /// Loaded custom keymaps from `.meow/keymaps.toml` files.
    pub(crate) custom_keymaps: Vec<meow_core::Keymap>,
    /// User-overridden keybindings from `~/.config/meow/keymap.toml`.
    pub(crate) user_keymaps: Vec<meow_engine::keymap_user::UserBinding>,
    /// Duplicate `(context, key)` conflicts among the user bindings.
    pub(crate) keymap_conflicts: Vec<(String, String)>,
    /// Persisted session state (MRU files, last workspace) in XDG state dir.
    pub(crate) state_store: meow_engine::state_store::StateStore,
    /// Async git status cache for Explorer/Tab badges.
    pub(crate) git_status: meow_engine::git_status::GitStatus,
    /// Per-buffer live git diff gutter state (added / modified / deleted).
    pub(crate) git_gutter: crate::view::view_git_gutter::GitGutterState,
    /// Go-to-Symbol sheet state.
    pub(crate) symbol_picker: crate::overlays::overlays_symbols::SymbolPickerState,
    /// Workspace-Wide Symbol Search sheet state (`Ctrl+T`).
    pub(crate) ws_symbol_picker: crate::overlays::overlays_ws_symbols::WsSymbolPickerState,
    /// Recent Workspaces switcher sheet state (`Ctrl+Shift+R`).
    pub(crate) recent_picker: crate::overlays::overlays_recent::RecentPickerState,
    /// Bottom Command Runner drawer state.
    pub(crate) runner: crate::runner_state::RunnerState,
    /// Git branch switcher sheet state (`Ctrl+Shift+B`).
    pub(crate) branch_picker: crate::overlays::overlays_branches::BranchPickerState,
    /// Code snippet picker state (`Edit: Insert Snippet`).
    pub(crate) snippet_picker: crate::overlays::overlays_snippets::SnippetPickerState,
    /// Active snippet tab-stop session (Insert-mode `Tab`/`Shift+Tab` stepping).
    pub(crate) snippet_session: Option<crate::snippet_session::SnippetSession>,
    /// A pending file comparison diff (clipboard / saved-on-disk) to render in
    /// the read-only diff viewer.
    pub(crate) compare_diff: Option<CompareDiff>,
    /// Source Control sidebar state (Ctrl+Shift+G).
    pub(crate) git_sidebar: crate::git_sidebar_state::GitSidebarState,
    /// Transient toast notifications (auto-dismissing).
    pub(crate) toast_manager: crate::toast::ToastManager,
    /// Preview state for the active buffer.
    pub(crate) preview_state: Option<PreviewState>,
    /// Cached parsed Markdown documents, keyed by `(buffer_id, revision)`.
    pub(crate) markdown_cache: crate::markdown_cache::MarkdownCache,
    /// Cached natural image dimensions `(w, h)` keyed by resolved image path.
    pub(crate) image_dimensions_cache: HashMap<std::path::PathBuf, (f32, f32)>,
    /// Paths being prefetched on the background executor.
    pub(crate) image_dimensions_pending: HashSet<std::path::PathBuf>,
    /// Which activity-rail button is currently hovered.
    pub(crate) hovered_rail: Option<activity_rail::RailDest>,
    /// Which explorer sidebar header button is currently hovered.
    pub(crate) hovered_sidebar_btn: Option<&'static str>,
    pub(crate) luna: LunaEngine,
    /// Consolidated Luna dock UI state.
    pub(crate) luna_ui: LunaUiState,
    /// Multi-agent coordinator for deterministic orchestration.
    pub(crate) luna_coordinator: MultiAgentCoordinator,
    /// The LSP manager owning all language-server processes.
    pub(crate) lsp: LspManager,
    /// Last LSP document version sent per path.
    pub(crate) doc_versions: HashMap<PathBuf, i32>,
    /// Find & Replace (Ctrl+H) overlay state.
    pub(crate) find_replace_open: bool,
    /// Whether the Find or Replace input has focus in the Find & Replace bar.
    pub(crate) find_replace_focus: bool,
    /// Find & Replace state machine.
    pub(crate) find_replace: meow_engine::find_replace::FindReplaceState,
    /// Vertical split-pane state (`Ctrl+\`).
    pub(crate) split: crate::split_state::SplitState,
    /// Live Grep replace mode state (`Ctrl+Shift+H`).
    pub(crate) grep_replace_open: bool,
    /// Replace query text.
    pub(crate) grep_replace_query: String,
    /// Whether the Replace input currently has focus.
    pub(crate) grep_replace_focused: bool,
    /// Project Search & Replace panel state (`Ctrl+Shift+F` / `Ctrl+Shift+H`).
    pub(crate) project_search: crate::project_search_ui::state::ProjectSearchState,
    /// Per-buffer code folding state.
    pub(crate) folds: crate::view::view_folds::FoldViewState,
    /// Cross-file jump list (`Ctrl-o` back / `Ctrl-i` forward).
    pub(crate) jump_list: meow_engine::jump_list::JumpList,
    /// Buffer marks keyed by `(path, char)` (`m<char>` / `'<char>`).
    pub(crate) jump_marks: std::collections::HashMap<(std::path::PathBuf, char), Position>,
    /// Awaiting a mark char after `m` (set) or `'`/`` ` `` (jump).
    pub(crate) mark_pending: Option<bool>,
    /// Keybindings sheet (`F1`) open state and live filter.
    pub(crate) keybindings_open: bool,
    pub(crate) keybindings_filter: String,
    pub(crate) keybindings_selected: usize,
    /// Last git-blame result for the status bar (`gb`).
    pub(crate) git_blame_info: Option<meow_engine::git_blame::BlameInfo>,
    /// Git hunk popover state (`gp`).
    pub(crate) git_hunk_popover_open: bool,
    pub(crate) git_hunk_lines: Vec<String>,
    /// Zen Mode state (`F11` / `View: Toggle Zen Mode`).
    pub(crate) zen: crate::view::view_zen::ZenState,
    /// Whether the breadcrumbs bar is shown beneath the tab bar.
    pub(crate) show_breadcrumbs: bool,
    /// Auto-detected indentation style of the active buffer.
    pub(crate) indent_style: meow_core::indent_detection::IndentStyle,
    /// Column ruler position (None / 80 / 100 / 120), cycled with Alt+R.
    pub(crate) column_ruler: Option<usize>,
    /// Luna composer prompt history for Up/Down navigation.
    pub(crate) prompt_history: meow_core::prompt_history::PromptHistory,
    pub(crate) outline_filter: String,
    pub(crate) outline_filter_focused: bool,
    pub(crate) outline_scroll: ScrollHandle,
    pub(crate) show_word_occurrences: bool,
    /// Opt-in performance telemetry HUD (top-right floating strip).
    pub(crate) perf_hud: crate::perf_hud::PerfHud,
    /// Go-to-Line modal input: `None` when closed, `Some(text)` when open.
    pub(crate) goto_line_input: Option<String>,
    /// Selected index in the live ex-command suggestion dropdown.
    pub(crate) ex_suggest_idx: usize,
    /// Open tab context menu: target tab index + anchor screen position.
    pub(crate) tab_context_menu: Option<crate::tabs::tab_context_menu::TabContextMenuState>,
}

/// A read-only file comparison diff ready to render in the diff viewer.
#[derive(Debug, Clone)]
pub(crate) struct CompareDiff {
    /// Title shown in the overlay header.
    pub(crate) title: String,
    /// Unified diff text to render.
    pub(crate) diff: String,
}

/// Route keys to the Project Search panel when it is open (query input,
/// navigation, replace toggles).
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

/// `BufferSnapshot` is defined in [`crate::view::view_snapshot::BufferSnapshot`].
pub(crate) use crate::view::view_snapshot::BufferSnapshot;
