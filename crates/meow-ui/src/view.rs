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
    pub(crate) cell_w: f32,
    pub(crate) cell_h: f32,
    pub(crate) screen_rows: usize,
    pub(crate) canvas_width: f32,
    pub(crate) canvas_origin_x: f32,
    /// Multi-buffer syntax highlight cache: only visible lines are tokenized,
    /// and each buffer's cache persists across renders so tab switches are
    /// zero full-file tokenization.
    pub(crate) syntax_cache: SyntaxCache,
    /// Shaped-line cache to avoid re-shaping unchanged visible lines.
    pub(crate) shaped_line_cache: ShapedLineCache,
    /// Last text written to the OS clipboard, used to avoid redundant writes
    /// and to detect when the external clipboard has newer content.
    pub(crate) last_clipboard_write: Option<String>,
    /// Single-entry cache of minimap line signatures, keyed by
    /// `(buffer_id, revision)`. Cursor-movement frames hit the cache and skip
    /// re-tokenization entirely.
    pub(crate) minimap_cache: MinimapCache,
    /// Cache of `(cell_w, cell_h)` from `measure_cell_metrics`, keyed by
    /// `(font_size_bits, code_font, line_height_bits)`. Cursor-movement frames
    /// skip repeated font shaping/measurement.
    #[expect(
        clippy::type_complexity,
        reason = "inline cache key/value tuple; kept inline to stay under the 300 LOC cap"
    )]
    pub(crate) cell_metrics_cache: Option<((u32, String, u32), (f32, f32))>,
    /// Monotonic generation counter for live-grep searches. Incremented on
    /// every keystroke in `Mode::LiveGrep`; async search tasks capture the
    /// generation at spawn time and abort if it has changed by the time results
    /// return, preventing stale results from overwriting a newer query.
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
    /// Scroll handle for the active preview viewport (Markdown / Binary Hex /
    /// zoomed Image). Reset to top whenever the active buffer switches so each
    /// preview starts at its beginning.
    pub(crate) preview_scroll_handle: ScrollHandle,
    /// Pending `g` prefix for explorer `gg` (go-to-top) navigation.
    pub(crate) explorer_g_pending: bool,
    /// Dynamic font size in px (default 14.0, clamped 10.0..=26.0). Changing
    /// this re-derives `cell_h` and invalidates `shaped_line_cache` so zoom is
    /// crisp and instantaneous.
    pub(crate) font_size: f32,
    /// Mouse drag state: anchor position of an in-progress drag-selection,
    /// or `None` when no drag is active.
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
    /// Bottom Command Runner drawer state.
    pub(crate) runner: crate::runner_state::RunnerState,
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
    /// Last git-blame result for the status bar (`gb`).
    pub(crate) git_blame_info: Option<meow_engine::git_blame::BlameInfo>,
    /// Git hunk popover state (`gp`): whether open and the hunk lines to show.
    pub(crate) git_hunk_popover_open: bool,
    pub(crate) git_hunk_lines: Vec<String>,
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
            runner: crate::runner_state::RunnerState::new(),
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
            git_blame_info: None,
            git_hunk_popover_open: false,
            git_hunk_lines: Vec::new(),
        };
        // Record the workspace root in the XDG session state store.
        if let Some(root) = view.session.workspace.root_dir.as_deref() {
            view.state_store.record_workspace(root);
        }
        // Reveal the active file in the explorer tree on startup (CLI arg or
        // QA action opened a file) so the sidebar shows the right file selected.
        if let Some(buf) = view.session.workspace.active_buffer()
            && let Some(path) = buf.path.as_deref()
            && let Some(explorer) = view.session.explorer.as_mut()
        {
            explorer.reveal_path(path);
            // Record the opened file in the MRU list.
            view.state_store.record_file_open(path);
        }
        // Load saved config (theme, fonts, editor options) from
        // ~/.config/meow/config.toml + <workspace>/.meow/config.toml so it
        // applies automatically on launch. This runs before the QA action so
        // that MEOW_QA_ACTION=light_theme can still override deterministically.
        view.reload_config(cx);
        // Deterministic visual-QA trigger: only active when MEOW_QA_ACTION is
        // set (zero overhead in normal usage). Lets the QA harness reach every
        // UI state without flaky OS keyboard injection.
        view.apply_qa_action(cx);
        // Kick off an async git-status refresh so Explorer/tab badges are
        // populated without blocking the UI thread.
        view.refresh_git_status(cx);
        // Load custom keymaps from .meow/keymaps.toml files.
        view.load_keymaps(cx);
        // Immediate focus so Home Screen keys work on Wayland/Hyprland without
        // an initial click, plus the activation observer below handles
        // re-focus whenever the window is (re)activated by the compositor.
        window.focus(&view.focus_handle);
        cx.observe_window_activation(window, |this, window, cx| {
            if window.is_window_active() {
                window.focus(&this.focus_handle);
                this.focused = true;
                // External disk-change detection on window focus regain.
                if this.session.check_active_buffer_external_changes() {
                    cx.notify();
                }
            }
        })
        .detach();
        // Trigger an immediate first paint so GPUI never submits a blank/black
        // first frame on Wayland/Hyprland cold start.
        cx.notify();
        // Initialize the LSP manager + zero-polling wake task.
        view.lsp_init(cx);
        // Open the active buffer's document (lazily spawns its language server).
        view.lsp_open_active_document();
        // Restore the saved workspace session (tabs, cursor, scroll, sidebar,
        // split) when launching with no file argument and QA mode is off.
        if should_restore_session {
            view.restore_workspace_session_if_empty(cx);
        }
        view
    }
}

/// `BufferSnapshot` is defined in [`crate::view_snapshot::BufferSnapshot`].
pub(crate) use crate::view_snapshot::BufferSnapshot;
