//! End-to-end LSP integration tests using a real stdio subprocess.

use std::env;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use meow_lsp::manager::{LspManager, WakeCallback};
use meow_lsp::types::*;

static MOCK_BINARY: std::sync::OnceLock<String> = std::sync::OnceLock::new();

fn setup_mock_binary() {
    let script = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("mock_lsp_server.py");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755));
    }
    let path_str = script.to_str().unwrap().to_string();
    MOCK_BINARY.get_or_init(|| {
        unsafe { env::set_var("MEOW_LSP_TEST_BINARY", &path_str) };
        path_str
    });
}

fn wait_until<F>(
    manager: &mut LspManager,
    wake_rx: &mpsc::Receiver<()>,
    timeout: Duration,
    mut handle: F,
) -> bool
where
    F: FnMut(LspEvent) -> bool,
{
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        while let Some(ev) = manager.try_next_event() {
            if handle(ev) {
                return true;
            }
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        let _ = wake_rx.recv_timeout(remaining.min(Duration::from_millis(25)));
    }
    false
}

#[test]
fn e2e_lsp_full_lifecycle() {
    setup_mock_binary();

    let (wake_tx, wake_rx) = mpsc::channel::<()>();
    let wake: WakeCallback = std::sync::Arc::new(move || {
        let _ = wake_tx.send(());
    });
    let mut manager = LspManager::new(Some(wake));

    let path = std::path::PathBuf::from("/test/main.c");
    let language_id = "c";

    manager.open_document(&path, language_id, "fn main() {}", 0);

    let mut saw_server_starting = false;
    let mut saw_server_ready = false;
    let mut saw_diagnostics = false;
    let ok = wait_until(&mut manager, &wake_rx, Duration::from_secs(10), |ev| {
        match ev {
            LspEvent::ServerStarting { .. } => saw_server_starting = true,
            LspEvent::ServerReady { .. } => saw_server_ready = true,
            LspEvent::Diagnostics { .. } => saw_diagnostics = true,
            _ => {}
        }
        saw_server_ready && saw_diagnostics
    });
    assert!(saw_server_starting, "should emit ServerStarting event");
    assert!(
        ok && saw_server_ready && saw_diagnostics,
        "should receive ServerReady + Diagnostics"
    );

    manager.change_document(&path, language_id, "fn main() {}\n", 1);
    manager
        .request_completion(&path, language_id, 0, 4, "fn main() {}")
        .expect("completion request should be sent");

    let saw_completion = wait_until(&mut manager, &wake_rx, Duration::from_secs(10), |ev| {
        if let LspEvent::Completion { items, .. } = ev {
            assert!(!items.is_empty(), "completion items should not be empty");
            return true;
        }
        false
    });
    assert!(saw_completion, "should receive Completion event");

    manager
        .request_hover(&path, language_id, 0, 0, "fn main() {}")
        .expect("hover request should be sent");

    let saw_hover = wait_until(&mut manager, &wake_rx, Duration::from_secs(10), |ev| {
        if let LspEvent::Hover { hover, .. } = ev {
            let hover = hover.expect("hover should return contents");
            assert!(
                hover.contents_markdown.contains("Mock Hover"),
                "hover should contain markdown"
            );
            return true;
        }
        false
    });
    assert!(saw_hover, "should receive Hover event");

    manager
        .request_definition(&path, language_id, 0, 0, "fn main() {}")
        .expect("definition request should be sent");

    let saw_definition = wait_until(&mut manager, &wake_rx, Duration::from_secs(10), |ev| {
        if let LspEvent::Definition { locations, .. } = ev {
            assert!(
                !locations.is_empty(),
                "definition locations should not be empty"
            );
            assert_eq!(locations[0].path, std::path::PathBuf::from("/test/lib.c"));
            return true;
        }
        false
    });
    assert!(saw_definition, "should receive Definition event");

    manager
        .request_rename(&path, language_id, 0, 0, "fn main() {}", "new_name")
        .expect("rename request should be sent");

    let saw_workspace_edit = wait_until(&mut manager, &wake_rx, Duration::from_secs(10), |ev| {
        if let LspEvent::WorkspaceEdit { changes } = ev {
            assert!(!changes.is_empty(), "workspace edit should have changes");
            return true;
        }
        false
    });
    assert!(saw_workspace_edit, "should receive WorkspaceEdit event");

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

    manager.open_document(&path, language_id, "fn main() {}", 0);

    let saw_diagnostics = wait_until(&mut manager, &wake_rx, Duration::from_secs(10), |ev| {
        matches!(ev, LspEvent::Diagnostics { .. })
    });
    assert!(
        saw_diagnostics,
        "queued didOpen should be delivered after initialized"
    );

    drop(manager);
}
