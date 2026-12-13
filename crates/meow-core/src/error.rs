use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("position out of bounds: line={line}, col={col}")]
    OutOfBounds { line: usize, col: usize },

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("plugin error: {0}")]
    Plugin(String),

    #[error("buffer not found: {0}")]
    BufferNotFound(crate::BufferId),
}
