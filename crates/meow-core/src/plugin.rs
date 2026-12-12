use crate::CoreError;

pub trait Plugin: Send + Sync {
    fn name(&self) -> &'static str;

    fn on_action(&mut self, _action: &crate::EditorAction) -> Result<(), CoreError> {
        Ok(())
    }

    fn on_redraw(&mut self, _batch: &crate::RedrawBatch) -> Result<(), CoreError> {
        Ok(())
    }
}
