use crate::EditorEvent;

/// A plugin can subscribe to editor events and mount its own UI panels.
///
/// `meow-luna` (the Step 2 AI agent) will implement this trait to receive live
/// buffer/save events and render a right-side GPUI panel without touching editor
/// internals.
pub trait Plugin: Send + Sync {
    fn name(&self) -> &'static str;

    /// Called when an editor event occurs.
    fn on_event(&mut self, _event: &EditorEvent) {}

    /// Optional: called when the plugin should mount its UI into the editor.
    fn mount(&mut self) {}
}
