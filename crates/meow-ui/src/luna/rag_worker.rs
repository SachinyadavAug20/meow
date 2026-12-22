//! Background RAG re-indexer.
//!
//! Walks the workspace root on a dedicated OS thread (never the GPUI main
//! thread), chunks each file, embeds it, and rebuilds the local hybrid index
//! off the critical 120 FPS render path. Results are delivered back to the UI
//! thread through an `mpsc` channel consumed by `cx.background_executor()` —
//! the same zero-polling pattern used by `composer_input.rs`.
//!
//! Pure `std` + `meow-luna` RAG: zero `gpui` in the worker thread, zero
//! `tokio`, `rmpv`, `nvim`.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc;
use std::thread;

use gpui::Context;

use crate::view::EditorView;
use meow_engine::luna::{ChunkId, ChunkKind, HybridIndex, chunk, embed};

/// Maximum file size to index (1 MiB). Keeps indexing fast and low-RAM on
/// 7 GB machines.
const MAX_INDEX_BYTES: u64 = 1_048_576;

/// Directory names always skipped during indexing.
const SKIP_DIRS: &[&str] = &[".git", "target", "node_modules", ".meow"];

/// Spawn a background RAG re-index of the workspace root.
///
/// Returns immediately if indexing is already in flight. On completion swaps
/// `view.luna_ui.rag_index` / `view.luna_ui.rag_chunks`, clears the indexing
/// flag, and posts a status message.
pub(crate) fn spawn_rag_reindex(view: &mut EditorView, cx: &mut Context<EditorView>) {
    if view.luna_ui.rag_indexing {
        return;
    }

    // Resolve the real workspace root, falling back to the cwd.
    let root = view
        .session
        .workspace
        .root_dir
        .clone()
        .unwrap_or_else(|| std::env::current_dir().unwrap_or(PathBuf::from(".")));

    view.luna_ui.rag_indexing = true;
    cx.notify();

    let (tx, rx) = mpsc::channel::<(HybridIndex, HashMap<ChunkId, String>)>();
    let result = Arc::new(std::sync::Mutex::new(
        None::<(HybridIndex, HashMap<ChunkId, String>)>,
    ));
    let result_for_task = result.clone();

    // Blocking file I/O + chunking + embedding lives on a dedicated OS thread.
    thread::spawn(move || {
        let (index, chunks) = build_index(&root);
        let _ = tx.send((index, chunks));
    });

    let weak = cx.entity().downgrade();
    cx.spawn(async move |_this, cx| {
        let result_for_task = result_for_task.clone();
        let _ = cx
            .background_executor()
            .spawn(async move {
                if let Ok(msg) = rx.recv() {
                    *result_for_task.lock().unwrap_or_else(|e| e.into_inner()) = Some(msg);
                }
            })
            .await;

        let Some(view) = weak.upgrade() else {
            return;
        };
        view.update(cx, |view, cx| {
            let msg = result.lock().unwrap_or_else(|e| e.into_inner()).take();
            match msg {
                Some((index, chunks)) => {
                    let count = index.len();
                    view.luna_ui.rag_index = index;
                    view.luna_ui.rag_chunks = chunks;
                    view.luna_ui.rag_chunk_count = count;
                    view.luna_ui.rag_indexing = false;
                    view.session
                        .workspace
                        .set_status(format!("Indexed {count} chunks"));
                    cx.notify();
                }
                None => {
                    view.luna_ui.rag_indexing = false;
                    cx.notify();
                }
            }
        })
        .ok();
    })
    .detach();
}

/// Walk `root` recursively, chunk every indexable file, embed it, and build
/// the hybrid index plus the chunk-content map.
fn build_index(root: &Path) -> (HybridIndex, HashMap<ChunkId, String>) {
    let mut index = HybridIndex::new();
    let mut chunks: HashMap<ChunkId, String> = HashMap::new();

    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(read_dir) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in read_dir.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let name = match path.file_name().and_then(|n| n.to_str()) {
                    Some(n) => n,
                    None => continue,
                };
                if SKIP_DIRS.contains(&name) {
                    continue;
                }
                stack.push(path);
                continue;
            }
            if !path.is_file() {
                continue;
            }
            if let Ok(meta) = fs::metadata(&path)
                && meta.len() > MAX_INDEX_BYTES
            {
                continue;
            }
            let kind = match chunk_kind_for(&path) {
                Some(k) => k,
                None => continue,
            };
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            for c in chunk(&path, &text, kind) {
                let vector = embed(&c.content, 64);
                index.add(&c, Some(vector));
                chunks.insert(c.id.clone(), c.content.clone());
            }
        }
    }
    (index, chunks)
}

/// Pick the `ChunkKind` for a file by extension.
fn chunk_kind_for(path: &Path) -> Option<ChunkKind> {
    let ext = path.extension().and_then(|e| e.to_str())?;
    let kind = match ext {
        "md" | "mdx" | "txt" | "rst" | "org" => ChunkKind::Markdown,
        "rs" | "ts" | "tsx" | "js" | "jsx" | "py" | "go" | "toml" | "json" | "yaml" | "yml"
        | "c" | "h" | "cpp" | "hpp" | "cs" | "java" | "kt" | "swift" | "rb" | "php" | "lua"
        | "ru" | "nix" | "tf" | "graphql" | "gql" | "sql" | "sh" | "bash" | "zsh" | "fish"
        | "dockerfile" | "make" | "mk" | "cmake" | "cfg" | "ini" | "conf" | "tex" | "latex" => {
            ChunkKind::Code
        }
        _ => return None,
    };
    Some(kind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_kind_markdown_for_text_extensions() {
        assert_eq!(
            chunk_kind_for(Path::new("README.md")),
            Some(ChunkKind::Markdown)
        );
        assert_eq!(
            chunk_kind_for(Path::new("notes.mdx")),
            Some(ChunkKind::Markdown)
        );
        assert_eq!(
            chunk_kind_for(Path::new("readme.txt")),
            Some(ChunkKind::Markdown)
        );
    }

    #[test]
    fn chunk_kind_code_for_source_extensions() {
        assert_eq!(chunk_kind_for(Path::new("lib.rs")), Some(ChunkKind::Code));
        assert_eq!(chunk_kind_for(Path::new("main.ts")), Some(ChunkKind::Code));
        assert_eq!(
            chunk_kind_for(Path::new("config.toml")),
            Some(ChunkKind::Code)
        );
    }

    #[test]
    fn chunk_kind_none_for_unknown_extensions() {
        assert_eq!(chunk_kind_for(Path::new("image.png")), None);
        assert_eq!(chunk_kind_for(Path::new("archive.zip")), None);
    }

    #[test]
    fn build_index_excludes_skipped_directories() {
        let dir =
            std::env::temp_dir().join(format!("meow-rag-exclude-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        std::fs::create_dir_all(dir.join(".git")).unwrap();
        std::fs::write(dir.join(".git").join("config.rs"), "git config\n").unwrap();
        std::fs::create_dir_all(dir.join("target")).unwrap();
        std::fs::write(dir.join("target").join("out.rs"), "out\n").unwrap();
        std::fs::create_dir_all(dir.join("node_modules")).unwrap();
        std::fs::write(dir.join("node_modules").join("pkg.md"), "pkg\n").unwrap();
        std::fs::create_dir_all(dir.join(".meow")).unwrap();
        std::fs::write(dir.join(".meow").join("x.rs"), "meow\n").unwrap();
        std::fs::write(dir.join("keep.rs"), "keep\n").unwrap();

        let (_index, chunks) = build_index(&dir);
        assert_eq!(chunks.len(), 1);
        let (id, _) = chunks.iter().next().unwrap();
        assert!(id.path.ends_with("keep.rs"));
        assert!(!id.path.contains("/.git/"));
        assert!(!id.path.contains("/target/"));
        assert!(!id.path.contains("/node_modules/"));
        assert!(!id.path.contains("/.meow/"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
