use crate::{EditorAction, RedrawBatch};
use std::future::Future;
use std::pin::Pin;

pub type EngineFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait EditorEngine: Send {
    type Error: std::error::Error + Send + Sync + 'static;

    fn send_action(&mut self, action: EditorAction) -> EngineFuture<'_, Result<(), Self::Error>>;

    fn next_redraw_batch(&mut self) -> EngineFuture<'_, Result<Option<RedrawBatch>, Self::Error>>;

    fn try_next_batch(&mut self) -> Option<RedrawBatch> {
        let _ = self;
        None
    }

    fn attach(&mut self, cols: u32, rows: u32) -> EngineFuture<'_, Result<(), Self::Error>> {
        let _ = (cols, rows);
        Box::pin(async move { Ok(()) })
    }
}
