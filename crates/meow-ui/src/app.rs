use meow_core::{EngineHandle, EngineReceiver};

pub struct EditorApp {
    pub engine: EngineHandle,
    pub receiver: EngineReceiver,
}

impl EditorApp {
    pub fn new(engine: EngineHandle, receiver: EngineReceiver) -> Self {
        Self { engine, receiver }
    }
}

impl Default for EditorApp {
    fn default() -> Self {
        let (engine, receiver, _ends) = meow_core::engine_channel();
        Self { engine, receiver }
    }
}
