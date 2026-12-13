use crate::Mode;

/// Events emitted by the editor core/engine that the UI and plugins can subscribe to.
#[derive(Debug, Clone)]
pub enum EditorEvent {
    /// A buffer was opened.
    BufferOpened(crate::BufferId),
    /// A buffer's contents changed.
    BufferChanged(crate::BufferId),
    /// A buffer was saved to disk.
    BufferSaved(crate::BufferId),
    /// The editor mode changed.
    ModeChanged(Mode),
    /// The user requested to quit the application.
    QuitRequested,
    /// A transient status message to show in the status bar.
    StatusMessage(String),
}
