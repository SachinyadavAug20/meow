use crate::{
    activity_rail,
    canvas_cache::ShapedLineCache,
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
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
pub struct EditorView {
    pub(crate) session: EditorSession,
    pub(crate) theme: Theme,
    /// Theme engine driving the active theme, live preview, and overrides.
    pub(crate) theme_engine: ThemeEngine,
    pub focus_handle: FocusHandle,
    pub(crate) focused: bool,
    /// Save hygiene: trim trailing whitespace on manual save when true.
    pub(crate) trim_trailing_whitespace: bool,
    /// Background workspace/git fingerprint watcher (started on startup).
    pub(crate) workspace_watcher: Option<meow_engine::WorkspaceWatcher>,
    /// Watcher event channel, polled each render frame.
    pub(crate) watcher_rx: Option<std::sync::mpsc::Receiver<meow_engine::WatchEvent>>,
    pub(crate) cell_w: f32,
    pub(crate) cell_h: f32,
    pub(crate) screen_rows: usize,
    pub(crate) canvas_width: f32,
    pub(crate) canvas_origin_x: f32,
    /// Multi-buffer syntax highlight cache; only visible lines are tokenized,
    /// each buffer's cache persists across renders so tab switches are cheap.
    pub(crate) syntax_cache: SyntaxCache,
    /// Shaped-line cache to avoid re-shaping unchanged visible lines.
    pub(crate) shaped_line_cache: ShapedLineCache,
    /// Last text written to the OS clipboard.
    pub(crate) last_clipboard_write: Option<String>,
    /// Single-entry cache of minimap line signatures.
    pub(crate) minimap_cache: MinimapCache,
    /// Cache of `(cell_w, cell_h)` from `measure_cell_metrics`, keyed by
    /// `(font_size_bits, code_font, line_height_bits)`.
    #[expect(
        clippy::type_complexity,
        reason = "inline cache key/value tuple; kept inline to stay under the 300 LOC cap"
    )]
    pub(crate) cell_metrics_cache: Option<((u32, String, u32), (f32, f32))>,
    /// Monotonic generation counter for live-grep searches.
    pub(crate) grep_generation: u64,
    /// Dynamic line-height multiplier (default 1.5, clamped 1.1..=2.2).
    pub(crate) line_height: f32,
    /// Theme picker modal state.
    pub(crate) theme_picker_open: bool,
    pub(crate) theme_picker_selected: usize,
    pub(crate) theme_picker_filter: String,
    /// Scroll handle for the explorer sidebar — a `UniformListScrollHandle` so
    /// `j`/`k`/`gg`/`G`/page navigation and file reveal use GPUI's native
    /// `scroll_to_item` with `ScrollStrategy` instead of manual `set_offset`.
    pub(crate) explorer_scroll_handle: UniformListScrollHandle,
    pub(crate) grep_scroll_handle: ScrollHandle,
    pub(crate) palette_scroll_handle: ScrollHandle,
    pub(crate) theme_picker_scroll_handle: ScrollHandle,
    pub(crate) file_picker_scroll_handle: ScrollHandle,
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
    /// Position of the last left-click (buffer column/line), used for
    /// double-click word selection.
    pub(crate) last_click_pos: Option<Position>,
    /// `true` while a debounced live-grep search task is in flight, used to
    /// show a "Searching…" indicator in the grep modal.
    pub(crate) is_grep_searching: bool,
    /// Command Palette modal state.
    pub(crate) palette_open: bool,
    pub(crate) palette_selected: usize,
    pub(crate) palette_filter: String,
    /// Built-in Command Palette command registry.
    pub(crate) palette: PaletteRegistry,
    /// Loaded custom keymaps from `.meow/keymaps.toml` files.
    pub(crate) custom_keymaps: Vec<meow_core::Keymap>,
    /// Persisted session state (MRU files, last workspace) in XDG state dir.
    pub(crate) state_store: meow_engine::state_store::StateStore,
    /// Async git status cache for Explorer/Tab badges.
    pub(crate) git_status: meow_engine::git_status::GitStatus,
    /// Per-buffer live git diff gutter state (added / modified / deleted).
    pub(crate) git_gutter: crate::view_git_gutter::GitGutterState,
    /// Go-to-Symbol sheet state.
    pub(crate) symbol_picker: crate::overlays_symbols::SymbolPickerState,
    /// Workspace-Wide Symbol Search sheet state (`Ctrl+T`).
    pub(crate) ws_symbol_picker: crate::overlays_ws_symbols::WsSymbolPickerState,
    /// Recent Workspaces switcher sheet state (`Ctrl+Shift+R`).
    pub(crate) recent_picker: crate::overlays_recent::RecentPickerState,
    /// Bottom Command Runner drawer state.
    pub(crate) runner: crate::runner_state::RunnerState,
    /// Git branch switcher sheet state (`Ctrl+Shift+B`).
    pub(crate) branch_picker: crate::overlays_branches::BranchPickerState,
    /// Code snippet picker state (`Edit: Insert Snippet`).
    pub(crate) snippet_picker: crate::overlays_snippets::SnippetPickerState,
    /// Source Control sidebar state (Ctrl+Shift+G).
    pub(crate) git_sidebar: crate::git_sidebar_state::GitSidebarState,
    /// Transient toast notifications (auto-dismissing).
    pub(crate) toast_manager: crate::toast::ToastManager,
    /// Preview state for the active buffer (image / PDF / binary) and preview
    /// mode for text buffers (Markdown / SVG Code | Preview | Split).
    pub(crate) preview_state: Option<PreviewState>,
    /// Cached parsed Markdown documents, keyed by `(buffer_id, revision)`.
    pub(crate) markdown_cache: crate::markdown_cache::MarkdownCache,
    /// Cached natural image dimensions `(w, h)` keyed by resolved image path.
    pub(crate) image_dimensions_cache: HashMap<std::path::PathBuf, (f32, f32)>,
    /// Paths being prefetched on the background executor (avoid duplicate decode tasks).
    pub(crate) image_dimensions_pending: HashSet<std::path::PathBuf>,
    /// Which activity-rail button is currently hovered, used to show its
    /// tooltip pill outside the 44px rail (never permanently visible).
    pub(crate) hovered_rail: Option<activity_rail::RailDest>,
    pub(crate) luna: LunaEngine,
    /// Consolidated Luna dock UI state.
    pub(crate) luna_ui: LunaUiState,
    /// Multi-agent coordinator for deterministic orchestration.
    pub(crate) luna_coordinator: MultiAgentCoordinator,
    /// The LSP manager owning all language-server processes.
    pub(crate) lsp: LspManager,
    /// Last LSP document version sent per path (avoid resending unchanged text).
    pub(crate) doc_versions: HashMap<PathBuf, i32>,
    /// Find & Replace (Ctrl+H) overlay state.
    pub(crate) find_replace_open: bool,
    /// Find & Replace state machine (query, replacement, matches, active index).
    pub(crate) find_replace: meow_engine::find_replace::FindReplaceState,
    /// Vertical split-pane state (Ctrl+\): secondary pane beside the primary canvas.
    pub(crate) split: crate::split_state::SplitState,
    /// Live Grep replace mode state (Ctrl+Shift+H).
    pub(crate) grep_replace_open: bool,
    /// Replace query text.
    pub(crate) grep_replace_query: String,
    /// Whether the Replace input currently has focus.
    pub(crate) grep_replace_focused: bool,
    /// Per-buffer code folding state.
    pub(crate) folds: crate::view_folds::FoldViewState,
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
    /// Git hunk popover state (`gp`): whether open and the hunk lines to show.
    pub(crate) git_hunk_popover_open: bool,
    pub(crate) git_hunk_lines: Vec<String>,
    /// Zen Mode state (`F11` / `View: Toggle Zen Mode`).
    pub(crate) zen: crate::view_zen::ZenState,
    /// Whether the breadcrumbs bar is shown beneath the tab bar (default on).
    pub(crate) show_breadcrumbs: bool,
    /// Auto-detected indentation style of the active buffer.
    pub(crate) indent_style: meow_core::indent_detection::IndentStyle,
    /// Column ruler position (None / 80 / 100 / 120), cycled with Alt+R.
    pub(crate) column_ruler: Option<usize>,
    /// Luna composer prompt history for Up/Down navigation.
    pub(crate) prompt_history: meow_core::prompt_history::PromptHistory,
    pub(crate) outline_filter: String,
    pub(crate) outline_scroll: ScrollHandle,
    /// Go-to-Line modal input: `None` when closed, `Some(text)` when open.
    pub(crate) goto_line_input: Option<String>,
}
impl EditorView {
    pub fn new(
        workspace: Workspace,
        theme: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
        should_restore_session: bool,
    ) -> Self {
        let focus_handle = cx.focus_handle();
        cx.activate(true);
        // Capture the code font before `theme` is moved into the struct so the theme engine can mirror it.
        let code_font = theme.code_font.clone();
        let mut view = Self {
            session: EditorSession::new(workspace),
            theme,
            theme_engine: {
                let mut engine = ThemeEngine::new();
                engine.set_code_font(code_font);
                engine
            },
            focus_handle,
            focused: false,
            trim_trailing_whitespace: true,
            workspace_watcher: None,
            watcher_rx: None,
            cell_w: 8.0,
            cell_h: 16.0,
            screen_rows: 30,
            canvas_width: 800.0,
            canvas_origin_x: 0.0,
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
            grep_scroll_handle: ScrollHandle::new(),
            palette_scroll_handle: ScrollHandle::new(),
            theme_picker_scroll_handle: ScrollHandle::new(),
            file_picker_scroll_handle: ScrollHandle::new(),
            preview_scroll_handle: ScrollHandle::new(),
            explorer_g_pending: false,
            font_size: 14.0,
            mouse_drag_start: None,
            last_click_time: None,
            last_click_pos: None,
            is_grep_searching: false,
            palette_open: false,
            palette_selected: 0,
            palette_filter: String::new(),
            palette: PaletteRegistry::default(),
            custom_keymaps: Vec::new(),
            state_store: meow_engine::state_store::StateStore::load(),
            git_status: meow_engine::git_status::GitStatus::default(),
            git_gutter: crate::view_git_gutter::GitGutterState::new(),
            symbol_picker: crate::overlays_symbols::SymbolPickerState::default(),
            ws_symbol_picker: crate::overlays_ws_symbols::WsSymbolPickerState::default(),
            recent_picker: crate::overlays_recent::RecentPickerState::default(),
            runner: crate::runner_state::RunnerState::new(),
            branch_picker: crate::overlays_branches::BranchPickerState::default(),
            snippet_picker: crate::overlays_snippets::SnippetPickerState::default(),
            git_sidebar: crate::git_sidebar_state::GitSidebarState::new(),
            toast_manager: crate::toast::ToastManager::default(),
            preview_state: None,
            markdown_cache: crate::markdown_cache::MarkdownCache::new(),
            image_dimensions_cache: HashMap::new(),
            image_dimensions_pending: HashSet::new(),
            hovered_rail: None,
            luna: LunaEngine::new(),
            luna_ui: LunaUiState::new(),
            luna_coordinator: MultiAgentCoordinator::new(),
            lsp: LspManager::new(None),
            doc_versions: HashMap::new(),
            find_replace_open: false,
            find_replace: meow_engine::find_replace::FindReplaceState::new(),
            split: crate::split_state::SplitState::new(),
            grep_replace_open: false,
            grep_replace_query: String::new(),
            grep_replace_focused: false,
            folds: crate::view_folds::FoldViewState::new(),
            jump_list: meow_engine::jump_list::JumpList::default(),
            jump_marks: std::collections::HashMap::new(),
            mark_pending: None,
            keybindings_open: false,
            keybindings_filter: String::new(),
            keybindings_selected: 0,
            git_blame_info: None,
            git_hunk_popover_open: false,
            git_hunk_lines: Vec::new(),
            zen: crate::view_zen::ZenState::default(),
            show_breadcrumbs: true,
            indent_style: meow_core::indent_detection::IndentStyle::default(),
            column_ruler: None,
            prompt_history: meow_core::prompt_history::PromptHistory::default(),
            outline_filter: String::new(),
            outline_scroll: ScrollHandle::new(),
            goto_line_input: None,
        };
        // Record the workspace root in the XDG session state store.
        if let Some(root) = view.session.workspace.root_dir.clone() {
            view.state_store.record_workspace(root.as_path());
            // Cache the project-rules source so the composer badge can render
            // without disk I/O on every frame.
            view.luna_ui.rules_source =
                meow_engine::luna::load_project_rules(&root).map(|r| r.source_rel);
            // Start the background workspace/git fingerprint watcher (unless MEOW_QA_ACTION is set).
            view.start_workspace_watcher(&root);
        }
        view.init_startup(window, cx, should_restore_session);
        view
    }
}

/// `BufferSnapshot` is defined in [`crate::view_snapshot::BufferSnapshot`].
pub(crate) use crate::view_snapshot::BufferSnapshot;
