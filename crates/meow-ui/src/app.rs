use meow_core::{CoreError, EditorEngine};
use std::sync::Arc;
use tokio::sync::Mutex as AsyncMutex;

type EngineArc = Arc<AsyncMutex<Box<dyn EditorEngine<Error = CoreError>>>>;

#[cfg(feature = "gpui")]
pub struct EditorApp {
    engine: Option<EngineArc>,
}

#[cfg(feature = "gpui")]
impl EditorApp {
    pub fn new(engine: Box<dyn EditorEngine<Error = CoreError>>) -> Self {
        Self {
            engine: Some(Arc::new(AsyncMutex::new(engine))),
        }
    }

    pub fn engine(&self) -> Option<&EngineArc> {
        self.engine.as_ref()
    }
}

#[cfg(not(feature = "gpui"))]
pub struct EditorApp;

#[cfg(not(feature = "gpui"))]
impl EditorApp {
    pub fn new() -> Self {
        Self
    }
}
