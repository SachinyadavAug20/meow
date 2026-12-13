use crate::{EditorAction, RedrawBatch};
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
}

pub struct EngineReceiver {
    batch_rx: mpsc::Receiver<RedrawBatch>,
}

impl EngineReceiver {
    pub fn try_recv(&self) -> Option<RedrawBatch> {
        self.batch_rx.try_recv().ok()
    }

    pub fn recv(&self) -> Result<RedrawBatch, mpsc::RecvError> {
        self.batch_rx.recv()
    }
}

pub struct EngineChannelEnds {
    pub action_rx: mpsc::Receiver<EditorAction>,
    pub batch_tx: mpsc::Sender<RedrawBatch>,
}

pub fn engine_channel() -> (EngineHandle, EngineReceiver, EngineChannelEnds) {
    let (action_tx, action_rx) = mpsc::channel();
    let (batch_tx, batch_rx) = mpsc::channel();
    (
        EngineHandle { action_tx },
        EngineReceiver { batch_rx },
        EngineChannelEnds {
            action_rx,
            batch_tx,
        },
    )
}
