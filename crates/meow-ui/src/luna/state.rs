//! Consolidated Luna UI state.
//!
//! All Luna UI-only state formerly scattered across `EditorView` lives here so
//! `view.rs` stays a thin coordinator (<= 250 LOC) and the Luna dock has a
//! single, obvious place to read/write its interactive state.
//!
//! Engine-owned pieces (`LunaEngine`, `MultiAgentCoordinator`, `ControlMachine`,
//! `Watchdog`) deliberately stay on `EditorView`; they are not UI state.

use gpui::ScrollHandle;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::Instant;

use crate::luna::dock_tabs::LunaTab;
use meow_core::luna::ContextPill;
use meow_engine::luna::{
    AgentId, CapturedAsset, ChunkId, CompiledPrompt, HybridIndex, LunaSession, PendingDiff,
    RecordingSession, SkillRegistry,
};

/// Which Luna input field currently owns the keyboard. While `Some`, ALL
/// printable characters, navigation keys, paste, select-all, and Enter route
/// only to that field — Vim Normal/Insert mode never intercepts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LunaInputField {
    ChatComposer,
    /// Index of the clarifying question whose custom answer is being typed.
    QuestionCustom(usize),
    ProxyDraft,
    SettingsModel,
    SettingsBaseUrl,
    SettingsApiKeyEnv,
    SkillsSearch,
    HumanVaultPath,
    HumanIncoming,
    HumanIntent,
    HumanDraft,
}

/// All Luna UI state, owned by `EditorView.luna_ui`.
pub struct LunaUiState {
    /// Whether the right-side Luna dock is open (`Ctrl+L` / rail icon).
    pub luna_open: bool,
    /// Whether the compact BYOK settings panel is open inside the dock.
    pub settings_open: bool,
    /// Index of the focused settings field (0=model, 1=base_url, 2=api_key_env).
    pub settings_focus: usize,
    /// Currently selected provider index (0=OpenAI Compatible, 1=Anthropic,
    /// 2=Gemini, 3=Ollama).
    pub settings_provider_idx: usize,
    /// Editable settings buffers (populated from config when the panel opens).
    pub settings_model: String,
    pub settings_base_url: String,
    pub settings_api_key_env: String,
    /// User-entered API key buffer. Only populated transiently in the UI; the
    /// full value is never logged. Displayed masked unless revealed.
    pub settings_api_key: String,
    /// Whether the API key buffer is currently masked (hidden).
    pub settings_api_key_hidden: bool,
    /// Set when the user explicitly clears the API key, so Save wipes the
    /// persisted key instead of leaving it unchanged.
    pub settings_api_key_cleared: bool,
    /// Transient inline feedback shown after Save ("Saved" or an error message).
    pub settings_status: Option<String>,
    /// Whether Local-Only Mode is enabled (only loopback hosts reachable).
    pub settings_local_only: bool,
    /// Set once the settings buffers have been populated from config on open;
    /// reset when the panel closes so the next open re-populates.
    pub settings_populated: bool,
    /// Transient result of the last "Test Connection" attempt.
    pub settings_connection_status: Option<String>,
    /// Whether a connection test is currently in flight.
    pub settings_connection_testing: bool,
    /// Current active tab inside the Luna dock.
    pub tab: LunaTab,
    /// User-supplied answers keyed by clarifying-question id.
    pub answers: HashMap<String, String>,
    /// Id of the clarifying question whose custom answer is being typed, if any.
    pub custom_qid: Option<String>,
    /// Maximum parallel agents (1-4), default 2 for 7GB RAM.
    pub max_parallel: AgentId,
    /// Skill registry for BYOK skill discovery and matching.
    pub skills: SkillRegistry,
    /// Live search query for the Skills tab marketplace / installed list.
    pub skills_search: String,
    /// Whether the Prompt Proxy review panel is open.
    pub proxy_open: bool,
    /// Compiled prompt awaiting user review before sending to main agent.
    pub compiled_prompt: Option<CompiledPrompt>,
    /// Raw prompt input for the Prompt Proxy.
    pub proxy_input: String,
    /// Current Luna composer input text.
    pub chat_input: String,
    /// UTF-8 char-boundary cursor index into `chat_input`, clamped to
    /// `chat_input.chars().count()`. The composer caret paints at this split
    /// point instead of always at the end of the text.
    pub composer_cursor: usize,
    /// Whether the composer has keyboard focus (click-to-focus on Wayland).
    pub composer_focused: bool,
    /// Whether the blinking composer caret is currently painted on.
    pub composer_blink_on: bool,
    /// Generation counter for the blink timer: incremented on each
    /// `reset_composer_blink()` so stale timer loops can self-terminate.
    pub composer_blink_gen: u64,
    /// Active `@file` mention query, if any (None when the mention picker is closed).
    pub mention_query: Option<String>,
    /// Selected row index within the mention picker.
    pub mention_selected: usize,
    /// Recent media captures for the Media tab gallery.
    pub media_captures: Vec<CapturedAsset>,
    /// Image paths attached from the Media gallery to the Prompt Proxy bar
    /// (deduplicated, rendered as removable chips).
    pub attached_images: Vec<String>,
    /// Label of the in-progress recording, if any.
    pub media_recording: Option<String>,
    /// Instant the current recording started, for the live timer badge.
    pub media_recording_start: Option<Instant>,
    /// In-flight recorder session, owned until `Stop` is pressed.
    pub media_session: Option<RecordingSession>,
    /// Local hybrid RAG index (chunks + BM25 + optional vectors).
    pub rag_index: HybridIndex,
    /// Chunk content keyed by id, for RAG snippet lookup in the drafter.
    pub rag_chunks: HashMap<ChunkId, String>,
    /// Editable GitHub PR reply draft shown in the Human tab.
    pub human_pr_draft: String,
    /// Incoming comment/thread text pasted into the Reply Drafter.
    pub human_incoming: String,
    /// Short intent for the reply drafter.
    pub human_intent: String,
    /// Current human-voice.md skill text.
    pub human_voice_skill: String,
    /// Files attached as context pills (`@file` mentions).
    pub context: Vec<ContextPill>,
    /// Scroll handle for the chat message stream, so tall threads never
    /// overflow or clip the composer / Prompt Proxy bar.
    pub chat_scroll: ScrollHandle,
    /// Whether the chat stream is pinned to the bottom (auto-scrolls on new
    /// messages). Set to false when the user scrolls up to read earlier
    /// messages; a "Jump to latest" pill is shown while detached.
    pub chat_pinned_to_bottom: bool,
    /// Indices of assistant messages whose thinking block is expanded.
    /// Collapsed by default so the clean Markdown answer stays front and center.
    pub expanded_thinking: HashSet<usize>,
    /// Indices of tool-call trace rows expanded to show their arguments +
    /// output summary (compact monospace preview).
    pub expanded_traces: HashSet<usize>,
    /// Whether the inline OpenCode-style tool-trace summary (shown right above
    /// the active assistant turn) is expanded to reveal individual rows.
    pub traces_expanded: bool,
    /// Which Luna input field currently owns the keyboard, if any.
    pub focused_luna_field: Option<LunaInputField>,
    /// Path to the human-voice.md vault (persisted across sessions).
    pub human_vault_path: Option<PathBuf>,
    /// Whether RAG is currently (re)indexing in the background.
    pub rag_indexing: bool,
    /// Number of RAG chunks indexed (derived, shown in the dock footer).
    pub rag_chunk_count: usize,
    /// Whether the Ctrl+K inline quick-edit bar is open.
    pub inline_edit_open: bool,
    /// Instruction text typed into the inline quick-edit bar.
    pub inline_edit_input: String,
    /// Whether the slash-prompt picker dropdown is open in the inline edit bar.
    pub prompt_picker_open: bool,
    /// Selected row index within the slash-prompt picker.
    pub prompt_picker_selected: usize,
    /// A `PendingDiff` awaiting user approval in the Luna dock. When `Some`,
    /// the diff review card is rendered and the loop runner is blocked until
    /// the user accepts or rejects.
    pub pending_diff: Option<PendingDiff>,
    /// Whether the session-history drawer is open.
    pub history_open: bool,
    /// Saved sessions loaded from `.meow/sessions/`, newest first.
    pub saved_sessions: Vec<LunaSession>,
    /// Relative path to the active project rules file (`.meow/rules.md` or `AGENTS.md`),
    /// populated on startup, config reload, and workspace switch so render() does
    /// zero disk I/O.
    pub rules_source: Option<String>,
    /// Bounded cache of parsed Markdown blocks for settled chat messages so
    /// streaming token deltas never re-parse unchanged conversation history.
    pub markdown_cache: RefCell<HashMap<u64, Vec<crate::luna::message_markdown::ChatBlock>>>,
}

impl LunaUiState {
    pub fn new() -> Self {
        Self {
            luna_open: false,
            settings_open: false,
            settings_focus: 0,
            settings_provider_idx: 0,
            settings_model: String::new(),
            settings_base_url: String::new(),
            settings_api_key_env: String::new(),
            settings_api_key: String::new(),
            settings_api_key_hidden: true,
            settings_api_key_cleared: false,
            settings_status: None,
            settings_local_only: false,
            settings_populated: false,
            settings_connection_status: None,
            settings_connection_testing: false,
            tab: LunaTab::Chat,
            answers: HashMap::new(),
            custom_qid: None,
            max_parallel: 2,
            skills: SkillRegistry::new().with_loaded_state(),
            skills_search: String::new(),
            proxy_open: false,
            compiled_prompt: None,
            proxy_input: String::new(),
            chat_input: String::new(),
            composer_cursor: 0,
            composer_focused: false,
            composer_blink_on: true,
            composer_blink_gen: 0,
            mention_query: None,
            mention_selected: 0,
            media_captures: Vec::new(),
            attached_images: Vec::new(),
            media_recording: None,
            media_recording_start: None,
            media_session: None,
            rag_index: HybridIndex::default(),
            rag_chunks: HashMap::new(),
            human_pr_draft: String::new(),
            human_incoming: String::new(),
            human_intent: String::new(),
            human_voice_skill: String::new(),
            context: Vec::new(),
            chat_scroll: ScrollHandle::new(),
            chat_pinned_to_bottom: true,
            expanded_thinking: HashSet::new(),
            expanded_traces: HashSet::new(),
            traces_expanded: false,
            focused_luna_field: None,
            human_vault_path: None,
            rag_indexing: false,
            rag_chunk_count: 0,
            inline_edit_open: false,
            inline_edit_input: String::new(),
            prompt_picker_open: false,
            prompt_picker_selected: 0,
            pending_diff: None,
            history_open: false,
            saved_sessions: Vec::new(),
            rules_source: None,
            markdown_cache: RefCell::new(HashMap::new()),
        }
    }

    /// Return cached Markdown blocks for settled chat messages (O(1) on scroll/stream deltas).
    pub(crate) fn cached_chat_blocks(
        &self,
        body: &str,
    ) -> Vec<crate::luna::message_markdown::ChatBlock> {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        body.hash(&mut hasher);
        let key = hasher.finish();
        let mut cache = self.markdown_cache.borrow_mut();
        if let Some(cached) = cache.get(&key) {
            return cached.clone();
        }
        let parsed = crate::luna::message_markdown::parse_chat_blocks(body);
        if cache.len() >= 256 {
            cache.clear();
        }
        cache.insert(key, parsed.clone());
        parsed
    }
}

impl Default for LunaUiState {
    fn default() -> Self {
        Self::new()
    }
}
