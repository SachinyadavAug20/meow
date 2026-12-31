//! Unified focus & UI-layer stack (`FocusStack` / `UiLayer`).
//!
//! Single source of truth for which UI layer owns keyboard input, which pane
//! shows the active 2px accent focus bar, whether the editor cursor paints
//! solid vs hollow, what the status bar active-layer pill displays, and how
//! `Esc` dismisses layers deterministically in LIFO order.
//!
//! Pure Rust, zero `gpui` dependencies.

/// Modal command sheets / pickers (mutually exclusive).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModalKind {
    Palette,
    FuzzyFinder,
    LiveGrep,
    ThemePicker,
    Symbols,
    WsSymbols,
    Keybindings,
    Branches,
    Snippets,
    GotoLine,
    RecentWorkspaces,
    Settings,
}

/// Blocking or inline confirmation / input dialogs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DialogKind {
    UnsavedChanges,
    SaveAs,
    LspRename,
    DeleteConfirm,
}

/// Explicit UI focus layers ordered from base (`Editor`) up to transient overlays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UiLayer {
    Editor,
    SplitSecondary,
    TabContextMenu,
    Explorer,
    GitCommit,
    CommandRunner,
    ProblemsDrawer,
    FindReplace,
    LunaChat,
    LunaMention,
    LunaSettings,
    LunaHistory,
    LunaSkillsSearch,
    InlineEdit,
    Modal(ModalKind),
    Dialog(DialogKind),
}

impl UiLayer {
    /// Whether this layer is a peer workspace pane (rather than a modal or
    /// sub-overlay stacked on top of a pane).
    pub fn is_peer_pane(self) -> bool {
        matches!(
            self,
            UiLayer::Editor
                | UiLayer::SplitSecondary
                | UiLayer::Explorer
                | UiLayer::GitCommit
                | UiLayer::CommandRunner
                | UiLayer::LunaChat
        )
    }
}

/// Ordered focus stack with invariant: `UiLayer::Editor` is always at index 0.
#[derive(Debug, Clone)]
pub struct FocusStack {
    stack: Vec<UiLayer>,
}

impl FocusStack {
    /// Construct a new stack with base layer `UiLayer::Editor`.
    pub fn new() -> Self {
        Self {
            stack: vec![UiLayer::Editor],
        }
    }

    /// The top layer currently owning keyboard input.
    pub fn top(&self) -> UiLayer {
        *self.stack.last().unwrap_or(&UiLayer::Editor)
    }

    /// Read-only view of the underlying stack from base (`Editor`) to top.
    pub fn layers(&self) -> &[UiLayer] {
        &self.stack
    }

    /// Whether `layer` is currently anywhere in the stack.
    pub fn contains(&self, layer: UiLayer) -> bool {
        self.stack.contains(&layer)
    }

    /// Push `layer` onto the top of the stack, deduplicating any prior entry
    /// so layers never stack twice. `UiLayer::Editor` always stays anchored at
    /// index 0.
    pub fn push(&mut self, layer: UiLayer) {
        if layer == UiLayer::Editor {
            if self.stack.first() != Some(&UiLayer::Editor) {
                self.stack.retain(|&l| l != UiLayer::Editor);
                self.stack.insert(0, UiLayer::Editor);
            }
            return;
        }
        self.stack.retain(|&l| l != layer);
        self.stack.push(layer);
    }

    /// Pop the top layer and return it. Never pops base `UiLayer::Editor`.
    pub fn pop(&mut self) -> Option<UiLayer> {
        if self.stack.len() <= 1 {
            return None;
        }
        self.stack.pop()
    }

    /// Remove a specific layer (e.g. when closed via mouse click). Never
    /// removes base `UiLayer::Editor`.
    pub fn remove(&mut self, layer: UiLayer) {
        if layer == UiLayer::Editor {
            return;
        }
        self.stack.retain(|&l| l != layer);
    }

    /// Switch cleanly between peer panes without leaking stacked modals,
    /// dialogs, or transient sub-overlays.
    pub fn focus_pane(&mut self, pane: UiLayer) {
        self.stack.clear();
        self.stack.push(UiLayer::Editor);
        if pane != UiLayer::Editor {
            self.stack.push(pane);
        }
    }

    /// Remove all `UiLayer::Modal(_)` layers to enforce modal mutual
    /// exclusion in a single call.
    pub fn clear_modals(&mut self) {
        self.stack.retain(|l| !matches!(l, UiLayer::Modal(_)));
    }

    /// Crisp status-bar label for the currently active layer.
    pub fn breadcrumb_label(&self) -> &'static str {
        match self.top() {
            UiLayer::Editor => "EDITOR",
            UiLayer::SplitSecondary => "SPLIT",
            UiLayer::TabContextMenu => "TAB CONTEXT",
            UiLayer::Explorer => "EXPLORER",
            UiLayer::GitCommit => "GIT",
            UiLayer::CommandRunner => "RUNNER",
            UiLayer::ProblemsDrawer => "PROBLEMS",
            UiLayer::FindReplace => "FIND",
            UiLayer::LunaChat => "LUNA",
            UiLayer::LunaMention => "LUNA · @FILE",
            UiLayer::LunaSettings => "LUNA · SETTINGS",
            UiLayer::LunaHistory => "LUNA · HISTORY",
            UiLayer::LunaSkillsSearch => "LUNA · SKILLS",
            UiLayer::InlineEdit => "LUNA · EDIT",
            UiLayer::Modal(ModalKind::Palette) => "PALETTE",
            UiLayer::Modal(ModalKind::FuzzyFinder) => "FILES",
            UiLayer::Modal(ModalKind::LiveGrep) => "GREP",
            UiLayer::Modal(ModalKind::ThemePicker) => "THEMES",
            UiLayer::Modal(ModalKind::Symbols) => "SYMBOLS",
            UiLayer::Modal(ModalKind::WsSymbols) => "WS SYMBOLS",
            UiLayer::Modal(ModalKind::Keybindings) => "KEYS",
            UiLayer::Modal(ModalKind::Branches) => "BRANCHES",
            UiLayer::Modal(ModalKind::Snippets) => "SNIPPETS",
            UiLayer::Modal(ModalKind::GotoLine) => "GOTO",
            UiLayer::Modal(ModalKind::RecentWorkspaces) => "RECENT",
            UiLayer::Modal(ModalKind::Settings) => "SETTINGS",
            UiLayer::Dialog(DialogKind::UnsavedChanges) => "CONFIRM",
            UiLayer::Dialog(DialogKind::SaveAs) => "SAVE AS",
            UiLayer::Dialog(DialogKind::LspRename) => "RENAME",
            UiLayer::Dialog(DialogKind::DeleteConfirm) => "DISCARD",
        }
    }
}

impl Default for FocusStack {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_stack_starts_with_editor_base() {
        let stack = FocusStack::new();
        assert_eq!(stack.top(), UiLayer::Editor);
        assert_eq!(stack.layers(), &[UiLayer::Editor]);
    }

    #[test]
    fn push_deduplicates_and_moves_to_top() {
        let mut stack = FocusStack::new();
        stack.push(UiLayer::LunaChat);
        stack.push(UiLayer::LunaMention);
        stack.push(UiLayer::LunaChat);
        assert_eq!(
            stack.layers(),
            &[UiLayer::Editor, UiLayer::LunaMention, UiLayer::LunaChat]
        );
        assert_eq!(stack.top(), UiLayer::LunaChat);
    }

    #[test]
    fn pop_is_lifo_and_protects_base_editor_layer() {
        let mut stack = FocusStack::new();
        stack.push(UiLayer::LunaChat);
        stack.push(UiLayer::LunaMention);
        assert_eq!(stack.pop(), Some(UiLayer::LunaMention));
        assert_eq!(stack.top(), UiLayer::LunaChat);
        assert_eq!(stack.pop(), Some(UiLayer::LunaChat));
        assert_eq!(stack.top(), UiLayer::Editor);
        assert_eq!(stack.pop(), None);
        assert_eq!(stack.top(), UiLayer::Editor);
    }

    #[test]
    fn remove_protects_editor_and_removes_targeted_layer() {
        let mut stack = FocusStack::new();
        stack.push(UiLayer::LunaChat);
        stack.push(UiLayer::Modal(ModalKind::Palette));
        stack.remove(UiLayer::Editor);
        assert!(stack.contains(UiLayer::Editor));
        stack.remove(UiLayer::LunaChat);
        assert_eq!(
            stack.layers(),
            &[UiLayer::Editor, UiLayer::Modal(ModalKind::Palette)]
        );
    }

    #[test]
    fn focus_pane_switches_cleanly_without_leaking_modals() {
        let mut stack = FocusStack::new();
        stack.push(UiLayer::LunaChat);
        stack.push(UiLayer::LunaSettings);
        stack.push(UiLayer::Modal(ModalKind::Palette));
        stack.focus_pane(UiLayer::GitCommit);
        assert_eq!(stack.layers(), &[UiLayer::Editor, UiLayer::GitCommit]);
        assert_eq!(stack.top(), UiLayer::GitCommit);

        stack.focus_pane(UiLayer::Editor);
        assert_eq!(stack.layers(), &[UiLayer::Editor]);
        assert_eq!(stack.top(), UiLayer::Editor);
    }

    #[test]
    fn clear_modals_enforces_mutual_exclusion() {
        let mut stack = FocusStack::new();
        stack.push(UiLayer::LunaChat);
        stack.push(UiLayer::Modal(ModalKind::Palette));
        stack.push(UiLayer::Modal(ModalKind::FuzzyFinder));
        stack.clear_modals();
        assert_eq!(stack.layers(), &[UiLayer::Editor, UiLayer::LunaChat]);
    }

    #[test]
    fn breadcrumb_labels_match_expected_ui_names() {
        let mut stack = FocusStack::new();
        assert_eq!(stack.breadcrumb_label(), "EDITOR");
        stack.push(UiLayer::LunaChat);
        assert_eq!(stack.breadcrumb_label(), "LUNA");
        stack.push(UiLayer::LunaSettings);
        assert_eq!(stack.breadcrumb_label(), "LUNA · SETTINGS");
        stack.push(UiLayer::Modal(ModalKind::Palette));
        assert_eq!(stack.breadcrumb_label(), "PALETTE");
        stack.push(UiLayer::Dialog(DialogKind::LspRename));
        assert_eq!(stack.breadcrumb_label(), "RENAME");
    }
}
