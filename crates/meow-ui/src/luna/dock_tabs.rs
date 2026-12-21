//! Tabs inside the Luna dock.
//!
//!   - `Chat` — the streaming AI chat (composer + message stream).
//!   - `Plan` — the deterministic plan DAG + approve/reject + watchdog banner.
//!   - `Agents` — stub for multi-agent orchestration (Prompt #3).
//!   - `Skills` — stub for the skills registry (Prompt #4).
//!   - `Human` — indexed Obsidian voice skill + editable GitHub PR reply draft.
//!   - `Media` — workflow screenshot / clip capture controls and gallery.

/// The active tab inside the Luna dock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LunaTab {
    #[default]
    Chat,
    Plan,
    Agents,
    Skills,
    Human,
    Media,
}

impl LunaTab {
    /// All tabs in display order.
    pub const ALL: [LunaTab; 6] = [
        LunaTab::Chat,
        LunaTab::Plan,
        LunaTab::Agents,
        LunaTab::Skills,
        LunaTab::Human,
        LunaTab::Media,
    ];

    /// Short label rendered on the tab button.
    pub fn label(self) -> &'static str {
        match self {
            LunaTab::Chat => "Chat",
            LunaTab::Plan => "Plan",
            LunaTab::Agents => "Agents",
            LunaTab::Skills => "Skills",
            LunaTab::Human => "Human",
            LunaTab::Media => "Media",
        }
    }
}
