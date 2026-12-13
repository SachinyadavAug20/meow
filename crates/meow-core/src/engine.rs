use crate::{EditorAction, RedrawBatch};
use async_channel::{Receiver, Sender};
use std::sync::mpsc;

pub struct EngineHandle {
    action_tx: mpsc::Sender<EditorAction>,
}

impl Clone for EngineHandle {
    fn clone(&self) -> Self {
        Self {
            action_tx: self.action_tx.clone(),
        }
    }
}

impl EngineHandle {
    pub fn send(&self, action: EditorAction) -> Result<(), mpsc::SendError<EditorAction>> {
        self.action_tx.send(action)
    }

    pub fn attach(&self, cols: u32, rows: u32) -> Result<(), mpsc::SendError<EditorAction>> {
        self.send(EditorAction::Attach { cols, rows })
    }

    pub fn input(&self, key: &str) -> Result<(), mpsc::SendError<EditorAction>> {
        self.send(EditorAction::KeyInput(key.to_string()))
    }

    pub fn resize(&self, cols: u32, rows: u32) -> Result<(), mpsc::SendError<EditorAction>> {
        self.send(EditorAction::Resize { cols, rows })
    }

    pub fn open_file(&self, path: &str) -> Result<(), mpsc::SendError<EditorAction>> {
        self.send(EditorAction::OpenFile(std::path::PathBuf::from(path)))
    }

    pub fn quit(&self) -> Result<(), mpsc::SendError<EditorAction>> {
        self.send(EditorAction::Quit)
    }

    pub fn mouse(
        &self,
        button: &str,
        action: &str,
        modifier: &str,
        grid: u32,
        row: u32,
        col: u32,
    ) -> Result<(), mpsc::SendError<EditorAction>> {
        self.send(EditorAction::Mouse {
            button: button.to_string(),
            action: action.to_string(),
            modifier: modifier.to_string(),
            grid,
            row,
            col,
        })
    }
}

/// Receiver for redraw batches from the engine.
///
/// Uses an `async_channel::Receiver` so it can be awaited asynchronously from a GPUI
/// background task, enabling an event-driven redraw loop instead of polling
/// inside `Render::render()`.
#[derive(Clone)]
pub struct EngineReceiver {
    batch_rx: Receiver<RedrawBatch>,
}

impl EngineReceiver {
    pub fn try_recv(&self) -> Option<RedrawBatch> {
        self.batch_rx.try_recv().ok()
    }

    pub fn recv(&self) -> impl std::future::Future<Output = Option<RedrawBatch>> + Send + 'static {
        let rx = self.batch_rx.clone();
        async move { rx.recv().await.ok() }
    }
}

pub struct EngineChannelEnds {
    pub action_rx: mpsc::Receiver<EditorAction>,
    pub batch_tx: Sender<RedrawBatch>,
}

pub fn engine_channel() -> (EngineHandle, EngineReceiver, EngineChannelEnds) {
    let (action_tx, action_rx) = mpsc::channel();
    let (batch_tx, batch_rx) = async_channel::unbounded();
    (
        EngineHandle { action_tx },
        EngineReceiver { batch_rx },
        EngineChannelEnds {
            action_rx,
            batch_tx,
        },
    )
}
