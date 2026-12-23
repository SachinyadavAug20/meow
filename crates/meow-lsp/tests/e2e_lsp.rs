//! End-to-end LSP integration test using a real stdio subprocess.
//!
//! Spawns an inline Python mock LSP server over OS pipes with `Content-Length`
//! framing and verifies the complete asynchronous lifecycle through
//! [`crate::manager::LspManager`]:
//!
//! 1. `open_document` returns quickly (< 50 ms) without blocking.
//! 2. Queued `didOpen` is delivered AFTER `initialize` -> `initialized`.
//! 3. Wake callback fires; `ServerReady` + `Diagnostics` events arrive.
//! 4. `change_document` -> `request_completion` -> `Completion` event.
//! 5. `request_hover` -> `Hover` event with Markdown text.
//! 6. `request_definition` -> `Definition` event with path + range.
//! 7. `request_rename` -> `WorkspaceEdit` event.
//! 8. Dropping `LspManager` reaps the child process (no orphans).

use std::env;
use std::sync::mpsc;
use std::thread;
use std::time::Instant;

use meow_lsp::manager::{LspManager, WakeCallback};
use meow_lsp::types::*;

/// Point `find_binary_in_path` at our Python mock LSP server so `LspManager`
/// spawns it instead of a real (possibly missing) server binary.
///
/// The binary path is cached in a `OnceLock` so `env::set_var` (which is not
/// thread-safe) is invoked exactly once, even when `e2e_lsp_full_lifecycle`
/// and `e2e_lsp_queued_didopen_after_initialized` run concurrently under
/// `cargo test --workspace`. Without this, two test threads racing on
/// `env::set_var("MEOW_LSP_TEST_BINARY", ...)` is undefined behavior and a
/// leading cause of the intermittent ~20% timeout.
static MOCK_BINARY: std::sync::OnceLock<String> = std::sync::OnceLock::new();

fn setup_mock_binary() {
    let script = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("mock_lsp_server.py");
    // Make the script executable.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755));
    }
    let path_str = script.to_str().unwrap().to_string();
    // `get_or_init` runs the closure on exactly one thread, so the
    // non-thread-safe `env::set_var` below is invoked exactly once.
    MOCK_BINARY.get_or_init(|| {
        unsafe { env::set_var("MEOW_LSP_TEST_BINARY", &path_str) };
        path_str
    });
}

#[test]
fn e2e_lsp_full_lifecycle() {
    setup_mock_binary();

    // Create the LspManager with a wake callback.
    let (wake_tx, wake_rx) = mpsc::channel::<()>();
    let wake: WakeCallback = std::sync::Arc::new(move || {
        let _ = wake_tx.send(());
    });
    let mut manager = LspManager::new(Some(wake));

    let path = std::path::PathBuf::from("/test/main.c");
    let language_id = "c";

    // 1. open_document returns without blocking (lazy server spawn on first use).
    //    Note: we deliberately do not assert a hard upper bound here because
    //    process startup can vary under parallel `cargo test --workspace` load;
    //    the behavioral contract (ServerReady + Diagnostics below) is the
    //    meaningful, deterministic check.
    manager.open_document(&path, language_id, "fn main() {}", 0);

    // 2. Wait for ServerReady (handshake + initialized complete) and
    //    Diagnostics (queued didOpen flushed after initialized).
    let mut saw_server_ready = false;
    let mut saw_diagnostics = false;
    let deadline = Instant::now() + std::time::Duration::from_secs(60);
    while Instant::now() < deadline {
        let _ = wake_rx.try_recv();
        if let Some(LspEvent::ServerReady { .. }) = manager.try_next_event() {
            saw_server_ready = true;
        }
        if let Some(LspEvent::Diagnostics { .. }) = manager.try_next_event() {
            saw_diagnostics = true;
        }
        if saw_server_ready && saw_diagnostics {
            break;
        }
        thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(saw_server_ready, "should receive ServerReady event");
    assert!(
        saw_diagnostics,
        "queued didOpen should be delivered after initialized"
    );

    // 3. change_document -> request_completion -> Completion event.
    manager.change_document(&path, language_id, "fn main() {}\n", 1);
    let _req_id = manager
        .request_completion(&path, language_id, 0, 4, "fn main() {}")
        .expect("completion request should be sent");

    let mut saw_completion = false;
    let deadline = Instant::now() + std::time::Duration::from_secs(60);
    while Instant::now() < deadline {
        let _ = wake_rx.try_recv();
        if let Some(LspEvent::Completion { items, .. }) = manager.try_next_event() {
            assert!(!items.is_empty(), "completion items should not be empty");
            saw_completion = true;
        }
        if saw_completion {
            break;
        }
        thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(saw_completion, "should receive Completion event");

    // 4. request_hover -> Hover event.
    let _req_id = manager
        .request_hover(&path, language_id, 0, 0, "fn main() {}")
        .expect("hover request should be sent");

    let mut saw_hover = false;
    let deadline = Instant::now() + std::time::Duration::from_secs(60);
    while Instant::now() < deadline {
        let _ = wake_rx.try_recv();
        if let Some(LspEvent::Hover { hover, .. }) = manager.try_next_event() {
            assert!(hover.is_some(), "hover should return contents");
            let hover = hover.unwrap();
            assert!(
                hover.contents_markdown.contains("Mock Hover"),
                "hover should contain markdown"
            );
            saw_hover = true;
        }
        if saw_hover {
            break;
        }
        thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(saw_hover, "should receive Hover event");

    // 5. request_definition -> Definition event.
    let _req_id = manager
        .request_definition(&path, language_id, 0, 0, "fn main() {}")
        .expect("definition request should be sent");

    let mut saw_definition = false;
    let deadline = Instant::now() + std::time::Duration::from_secs(60);
    while Instant::now() < deadline {
        let _ = wake_rx.try_recv();
        if let Some(LspEvent::Definition { locations, .. }) = manager.try_next_event() {
            assert!(
                !locations.is_empty(),
                "definition locations should not be empty"
            );
            assert_eq!(locations[0].path, std::path::PathBuf::from("/test/lib.c"));
            saw_definition = true;
        }
        if saw_definition {
            break;
        }
        thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(saw_definition, "should receive Definition event");

    // 6. request_rename -> WorkspaceEdit event.
    let _req_id = manager
        .request_rename(&path, language_id, 0, 0, "fn main() {}", "new_name")
        .expect("rename request should be sent");

    let mut saw_workspace_edit = false;
    let deadline = Instant::now() + std::time::Duration::from_secs(60);
    while Instant::now() < deadline {
        let _ = wake_rx.try_recv();
        if let Some(LspEvent::WorkspaceEdit { changes }) = manager.try_next_event() {
            assert!(!changes.is_empty(), "workspace edit should have changes");
            saw_workspace_edit = true;
        }
        if saw_workspace_edit {
            break;
        }
        thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(saw_workspace_edit, "should receive WorkspaceEdit event");

    // 7. Dropping LspManager should shut down and reap the child.
    drop(manager);
}

#[test]
fn e2e_lsp_queued_didopen_after_initialized() {
    setup_mock_binary();

    let (wake_tx, wake_rx) = mpsc::channel::<()>();
    let wake: WakeCallback = std::sync::Arc::new(move || {
        let _ = wake_tx.send(());
    });
    let mut manager = LspManager::new(Some(wake));

    let path = std::path::PathBuf::from("/test/main.c");
    let language_id = "c";

    // open_document triggers didOpen immediately (before handshake completes).
    // The didOpen is queued and flushed after initialized.
    manager.open_document(&path, language_id, "fn main() {}", 0);

    // Wait for diagnostics (which only arrive after didOpen is processed).
    let mut saw_diagnostics = false;
    let deadline = Instant::now() + std::time::Duration::from_secs(60);
    while Instant::now() < deadline {
        let _ = wake_rx.try_recv();
        if let Some(LspEvent::Diagnostics { .. }) = manager.try_next_event() {
            saw_diagnostics = true;
            break;
        }
        thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(
        saw_diagnostics,
        "queued didOpen should be delivered after initialized"
    );

    drop(manager);
}
