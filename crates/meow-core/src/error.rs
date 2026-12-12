use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("grid operation out of bounds: row={row}, col={col}")]
    OutOfBounds { row: usize, col: usize },

    #[error("invalid cell attribute")]
    InvalidAttribute,

    #[error("engine not initialized")]
    EngineNotInitialized,

    #[error("plugin error: {0}")]
    Plugin(String),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}
