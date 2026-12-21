//! Simple broadcast: one sender, multiple receivers. Each message is delivered
//! to all receivers. Used so the handshake thread and the main event loop can
//! both observe incoming server messages without racing on a single `mpsc`
//! receiver.

use std::sync::mpsc;
use std::sync::{Arc, Mutex};

/// Simple broadcast: one sender, multiple receivers. Each message is delivered
/// to all receivers. Used so the handshake thread and the main event loop can
/// both observe incoming server messages without racing on a single `mpsc`
/// receiver.
#[derive(Clone, Default)]
pub(crate) struct Broadcaster {
    senders: Arc<Mutex<Vec<mpsc::Sender<serde_json::Value>>>>,
}

impl Broadcaster {
    pub(crate) fn send(&self, msg: serde_json::Value) {
        let senders = self.senders.lock().unwrap_or_else(|e| e.into_inner());
        let mut dead: Vec<usize> = Vec::new();
        for (i, s) in senders.iter().enumerate() {
            if s.send(msg.clone()).is_err() {
                dead.push(i);
            }
        }
        if !dead.is_empty() {
            let mut senders = self.senders.lock().unwrap_or_else(|e| e.into_inner());
            for i in dead.into_iter().rev() {
                senders.remove(i);
            }
        }
    }

    pub(crate) fn add_receiver(&self) -> mpsc::Receiver<serde_json::Value> {
        let (tx, rx) = mpsc::channel();
        self.senders
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(tx);
        rx
    }
}
