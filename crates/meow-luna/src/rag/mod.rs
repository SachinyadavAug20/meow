//! Local hybrid RAG engine for workspaces and Obsidian vaults.
//!
//! Structure-aware chunking + BM25 inverted index + optional embedding
//! vector store, fused with Reciprocal Rank Fusion. Serializes to JSON for
//! instant warm reload.
//!
//! Pure `std` + `serde`: zero `gpui`, `tokio`, `rmpv`, `nvim`. No external
//! DB servers.

pub mod bm25;
pub mod chunker;
pub mod hybrid;
pub mod tokenizer;
pub mod vector;

pub use bm25::{BM25Index, BM25Result, Doc, tokenize};
pub use chunker::{Chunk, ChunkId, ChunkKind, chunk};
pub use hybrid::{HybridIndex, Snippet};
pub use vector::{VectorDoc, VectorStore, cosine_similarity, embed};
