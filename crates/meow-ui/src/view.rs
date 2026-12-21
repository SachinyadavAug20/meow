use crate::{
    activity_rail,
    canvas_cache::ShapedLineCache,
    luna::dock_tabs::LunaTab,
    minimap::MinimapCache,
    preview::PreviewState,
    syntax_cache::SyntaxCache,
    theme::{Theme, ThemeEngine},
};
use gpui::{Context, FocusHandle, ScrollHandle, UniformListScrollHandle, Window};
use meow_core::Position;
use meow_engine::{
    EditorSession, luna::AgentId, luna::CapturedAsset, luna::ChunkId, luna::CompiledPrompt,
    luna::HybridIndex, luna::LunaEngine, luna::MultiAgentCoordinator, luna::RecordingSession,
    luna::SkillRegistry, palette::PaletteRegistry, workspace::Workspace,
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
    /// Transient toast notifications (auto-dismissing).
    pub(crate) toast_manager: crate::toast::ToastManager,
    /// Preview state for the active buffer (image / PDF / binary) and preview
    /// mode for text buffers (Markdown / SVG Code | Preview | Split).
    pub(crate) preview_state: Option<PreviewState>,
    /// Cached parsed Markdown documents, keyed by `(buffer_id, revision)`.
    /// Avoids full-document re-parsing on every render frame.
    pub(crate) markdown_cache: crate::markdown_cache::MarkdownCache,
    /// Cached natural image dimensions `(w, h)` keyed by resolved image path,
    /// so images are never re-decoded per render frame.
    pub(crate) image_dimensions_cache: HashMap<std::path::PathBuf, (f32, f32)>,
    /// Paths currently being prefetched on the background executor, so we
    /// don't spawn duplicate decode tasks on every render frame.
    pub(crate) image_dimensions_pending: HashSet<std::path::PathBuf>,
    /// Which activity-rail button is currently hovered, used to show its
    /// tooltip pill outside the 44px rail (never permanently visible).
    pub(crate) hovered_rail: Option<activity_rail::RailDest>,
    /// `meow-luna` AI assistant engine (streaming chat, diff proposals).
    pub(crate) luna: LunaEngine,
    /// Whether the right-side Luna dock is open (`Ctrl+L` / rail icon).
    pub(crate) luna_open: bool,
    /// Whether the compact BYOK settings panel is open inside the dock.
    pub(crate) luna_settings_open: bool,
    /// Index of the focused settings field (0=model, 1=base_url, 2=api_key_env).
    pub(crate) luna_settings_focus: usize,
    /// Currently selected provider index (0=OpenAI Compatible, 1=Anthropic,
    /// 2=Gemini, 3=Ollama).
    pub(crate) luna_settings_provider_idx: usize,
    /// Editable settings buffers (populated from config when the panel opens).
    pub(crate) luna_settings_model: String,
    pub(crate) luna_settings_base_url: String,
    pub(crate) luna_settings_api_key_env: String,
    /// Current active tab inside the Luna dock.
    pub(crate) luna_tab: LunaTab,
    /// User-supplied answers keyed by clarifying-question id.
    pub(crate) luna_answers: HashMap<String, String>,
    /// Id of the clarifying question whose custom answer is being typed, if any.
    pub(crate) luna_custom_qid: Option<String>,
    /// Multi-agent coordinator for deterministic orchestration.
    pub(crate) luna_coordinator: MultiAgentCoordinator,
    /// Maximum parallel agents (1-4), default 2 for 7GB RAM.
    pub(crate) luna_max_parallel: AgentId,
    /// Skill registry for BYOK skill discovery and matching.
    pub(crate) luna_skills: SkillRegistry,
    /// Whether the Prompt Proxy review panel is open.
    pub(crate) luna_proxy_open: bool,
    /// Compiled prompt awaiting user review before sending to main agent.
    pub(crate) luna_compiled_prompt: Option<CompiledPrompt>,
    /// Raw prompt input for the Prompt Proxy.
    pub(crate) luna_proxy_input: String,
    /// Current Luna composer input text.
    pub(crate) luna_input: String,
    /// Recent media captures for the Media tab gallery.
    pub(crate) luna_media_captures: Vec<CapturedAsset>,
    /// Label of the in-progress recording, if any.
    pub(crate) luna_media_recording: Option<String>,
    /// Instant the current recording started, for the live timer badge.
    pub(crate) luna_media_recording_start: Option<std::time::Instant>,
    /// In-flight recorder session, owned until `Stop` is pressed.
    pub(crate) luna_media_session: Option<RecordingSession>,
    /// Local hybrid RAG index (chunks + BM25 + optional vectors).
    pub(crate) luna_rag_index: HybridIndex,
    /// Chunk content keyed by id, for RAG snippet lookup in the drafter.
    pub(crate) luna_rag_chunks: HashMap<ChunkId, String>,
    /// Editable GitHub PR reply draft shown in the Human tab.
    pub(crate) luna_human_pr_draft: String,
    /// Incoming comment/thread text pasted into the Reply Drafter.
    pub(crate) luna_human_incoming: String,
    /// Short intent for the reply drafter.
    pub(crate) luna_human_intent: String,
    /// Current human-voice.md skill text.
    pub(crate) luna_human_voice_skill: String,
    /// Files attached as context pills (`@file` mentions).
    pub(crate) luna_context: Vec<meow_core::luna::ContextPill>,
    /// The LSP manager owning all language-server processes.
    pub(crate) lsp: LspManager,
    /// Last LSP document version sent per path, used to avoid resending
    /// unchanged text on every edit.
    pub(crate) doc_versions: HashMap<PathBuf, i32>,
}
impl EditorView {
    pub fn new(
        workspace: Workspace,
        theme: Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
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
            toast_manager: crate::toast::ToastManager::default(),
            preview_state: None,
            markdown_cache: crate::markdown_cache::MarkdownCache::new(),
            image_dimensions_cache: HashMap::new(),
            image_dimensions_pending: HashSet::new(),
            hovered_rail: None,
            luna: LunaEngine::new(),
            luna_open: false,
            luna_settings_open: false,
            luna_settings_focus: 0,
            luna_settings_provider_idx: 0,
            luna_settings_model: String::new(),
            luna_settings_base_url: String::new(),
            luna_settings_api_key_env: String::new(),
            luna_tab: LunaTab::Chat,
            luna_answers: HashMap::new(),
            luna_custom_qid: None,
            luna_coordinator: MultiAgentCoordinator::new(),
            luna_max_parallel: 2,
            luna_skills: SkillRegistry::new(),
            luna_proxy_open: false,
            luna_compiled_prompt: None,
            luna_proxy_input: String::new(),
            luna_input: String::new(),
            luna_media_captures: Vec::new(),
            luna_media_recording: None,
            luna_media_recording_start: None,
            luna_media_session: None,
            luna_rag_index: HybridIndex::new(),
            luna_rag_chunks: HashMap::new(),
            luna_human_pr_draft: String::new(),
            luna_human_incoming: String::new(),
            luna_human_intent: String::new(),
            luna_human_voice_skill: String::new(),
            luna_context: Vec::new(),
            lsp: LspManager::new(None),
            doc_versions: HashMap::new(),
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
        view
    }
}

/// `BufferSnapshot` is defined in [`crate::view_snapshot::BufferSnapshot`].
pub(crate) use crate::view_snapshot::BufferSnapshot;
