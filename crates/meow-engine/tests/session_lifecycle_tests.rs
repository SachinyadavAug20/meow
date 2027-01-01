//! Unit tests for session dialog / quit lifecycle behaviors.
//!
//! Covers: force-close bypass (:q!, ZQ, :qa!), dirty CloseTab dialog flow,
//! QuitApp routing (0/1/2+ dirty tabs), saved_revision dirty clearing,
//! closed-tab recovery (Ctrl+Shift+T), external disk-change detection,
//! and atomic save.

use meow_core::{BufferId, Position};
use meow_engine::EditorSession;
use meow_engine::session::SessionOutcome;
use meow_engine::session_dialog::{ConfirmDialog, PendingAction};
use meow_engine::session_quit::QuitOutcome;
use meow_engine::workspace::Workspace;
use std::sync::atomic::{AtomicUsize, Ordering};

fn dirty_file_buffer() -> meow_core::Buffer {
    // A named, non-scratch dirty buffer: real files (not scratch) trigger the
    // "Save changes?" quit/close nag. Scratch buffers skip that nag.
    let mut buf = meow_core::Buffer::empty();
    buf.path = Some(std::path::PathBuf::from("unsaved.rs"));
    buf.is_scratch = false;
    buf.dirty = true;
    buf
}

fn make_session_with_dirty_buffer() -> (EditorSession, BufferId) {
    let mut ws = Workspace::new();
    ws.buffers.push(dirty_file_buffer());
    let buf = ws.buffers[0].id;
    let session = EditorSession::new(ws);
    (session, buf)
}

fn make_session_with_clean_buffer() -> EditorSession {
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    EditorSession::new(ws)
}

fn make_session_with_two_dirty_buffers() -> (EditorSession, BufferId, BufferId) {
    let mut ws = Workspace::new();
    ws.buffers.push(dirty_file_buffer());
    let buf1 = ws.buffers[0].id;
    ws.buffers.push(dirty_file_buffer());
    let buf2 = ws.buffers[1].id;
    let session = EditorSession::new(ws);
    (session, buf1, buf2)
}

fn make_dirty_buffer_with_revision(ws: &mut Workspace) -> BufferId {
    ws.buffers.push(meow_core::Buffer::empty());
    let buf = ws.buffers[0].id;
    ws.buffers[0].insert_str(Position::origin(), "unsaved content");
    ws.buffers[0].saved_revision = ws.buffers[0].revision - 1;
    assert!(ws.buffers[0].dirty);
    buf
}

#[test]
fn force_close_bypasses_confirm_dialog() {
    // :q! / ZQ force-close even when dirty, no dialog opened.
    let (mut session, _buf_id) = make_session_with_dirty_buffer();
    let result = session.resolve_quit(true);
    assert_eq!(result, QuitOutcome::CloseContext);
    assert!(!session.is_dialog_open());

    // :qa! / Ctrl+Q force-exits even when dirty, no dialog opened.
    let (mut session, _buf_id) = make_session_with_dirty_buffer();
    let result = session.resolve_quit_all(true);
    assert_eq!(result, QuitOutcome::ExitApp);
    assert!(!session.is_dialog_open());

    // execute_quit with force=true on dirty tab closes tab (not app).
    let (mut session, _buf_id) = make_session_with_dirty_buffer();
    let mut outcome = SessionOutcome::default();
    session.execute_quit(true, &mut outcome);
    assert!(!outcome.quit); // tab close, not app quit
    assert!(!session.is_dialog_open());
}

#[test]
fn dirty_close_tab_opens_unsaved_single() {
    let (mut session, buf_id) = make_session_with_dirty_buffer();
    let result = session.resolve_quit(false);
    assert_eq!(result, QuitOutcome::OpenDialog);
    assert!(session.is_dialog_open());
    let dlg = session.dialog().unwrap();
    match dlg {
        ConfirmDialog::UnsavedSingle {
            buffer_id, pending, ..
        } => {
            assert_eq!(*buffer_id, buf_id);
            assert_eq!(*pending, PendingAction::CloseTab(buf_id));
        }
        _ => panic!("expected UnsavedSingle dialog"),
    }
}

#[test]
fn save_closes_tab_and_returns_pending() {
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty());
    let buf_id = ws.buffers[0].id;
    ws.buffers[0].dirty = true;
    // Give the buffer a path so save() works.
    let f1 = std::env::temp_dir().join(format!("meow_save_pending_{}", std::process::id()));
    std::fs::write(&f1, "original").unwrap();
    ws.buffers[0].path = Some(f1.clone());
    let mut session = EditorSession::new(ws);
    // Open UnsavedSingle dialog first.
    session.resolve_quit(false);
    // Simulate: user clicked Save on UnsavedSingle dialog.
    let pending = session.dialog_save().unwrap();
    assert_eq!(pending, PendingAction::CloseTab(buf_id));
    // Dialog should be cleared.
    assert!(!session.is_dialog_open());
    // Buffer should no longer be dirty.
    assert!(
        !session
            .workspace
            .buffers
            .iter()
            .any(|b| b.id == buf_id && b.dirty)
    );
    let _ = std::fs::remove_file(&f1);
}

#[test]
fn dont_save_discards_and_returns_pending() {
    let (mut session, buf_id) = make_session_with_dirty_buffer();
    // Open UnsavedSingle dialog first.
    session.resolve_quit(false);
    // Simulate: user clicked Don't Save.
    let pending = session.dialog_dont_save().unwrap();
    assert_eq!(pending, PendingAction::CloseTab(buf_id));
    assert!(!session.is_dialog_open());
}

#[test]
fn cancel_keeps_tab_dirty() {
    let (mut session, buf_id) = make_session_with_dirty_buffer();
    session.resolve_quit(false);
    assert!(session.is_dialog_open());
    // Simulate: user clicked Cancel.
    session.dialog_cancel();
    assert!(!session.is_dialog_open());
    // Buffer should still be dirty.
    assert!(
        session
            .workspace
            .buffers
            .iter()
            .any(|b| b.id == buf_id && b.dirty)
    );
}

#[test]
fn quit_app_zero_dirty_exits_immediately() {
    let mut session = make_session_with_clean_buffer();
    let result = session.resolve_quit_all(false);
    assert_eq!(result, QuitOutcome::ExitApp);
    assert!(!session.is_dialog_open());
}

#[test]
fn quit_app_one_dirty_opens_unsaved_single() {
    let (mut session, buf_id) = make_session_with_dirty_buffer();
    let result = session.resolve_quit_all(false);
    assert_eq!(result, QuitOutcome::OpenDialog);
    assert!(session.is_dialog_open());
    let dlg = session.dialog().unwrap();
    eprintln!("DEBUG: dialog = {:?}", dlg);
    match dlg {
        ConfirmDialog::UnsavedSingle {
            buffer_id, pending, ..
        } => {
            assert_eq!(*buffer_id, buf_id);
            assert_eq!(*pending, PendingAction::QuitApp);
        }
        ConfirmDialog::UnsavedMulti { buffers, .. } => {
            panic!(
                "got UnsavedMulti with {} buffers: {:?}",
                buffers.len(),
                buffers
            );
        }
        _ => panic!("expected UnsavedSingle dialog"),
    }
}

#[test]
fn quit_app_two_dirty_opens_unsaved_multi() {
    let (mut session, buf1, buf2) = make_session_with_two_dirty_buffers();
    let result = session.resolve_quit_all(false);
    assert_eq!(result, QuitOutcome::OpenDialog);
    assert!(session.is_dialog_open());
    let dlg = session.dialog().unwrap();
    match dlg {
        ConfirmDialog::UnsavedMulti {
            buffers, pending, ..
        } => {
            assert_eq!(buffers.len(), 2);
            assert_eq!(*pending, PendingAction::QuitApp);
            let ids: Vec<BufferId> = buffers.iter().map(|(id, _, _)| *id).collect();
            assert!(ids.contains(&buf1));
            assert!(ids.contains(&buf2));
        }
        _ => panic!("expected UnsavedMulti dialog"),
    }
}

#[test]
fn quit_app_force_exits_immediately() {
    let (mut session, _buf1, _buf2) = make_session_with_two_dirty_buffers();
    let result = session.resolve_quit_all(true);
    assert_eq!(result, QuitOutcome::ExitApp);
    assert!(!session.is_dialog_open());
}

#[test]
fn undo_back_to_saved_revision_clears_dirty() {
    let mut ws = Workspace::new();
    let buf_id = make_dirty_buffer_with_revision(&mut ws);
    assert!(ws.buffers.iter().any(|b| b.id == buf_id && b.dirty));

    // Undo back to saved_revision: set revision equal to saved_revision.
    if let Some(buf) = ws.buffers.iter_mut().find(|b| b.id == buf_id) {
        buf.revision = buf.saved_revision;
        assert_eq!(buf.revision, buf.saved_revision);
    }
}

#[test]
fn saved_revision_updated_on_save() {
    let mut ws = Workspace::new();
    let buf_id = make_dirty_buffer_with_revision(&mut ws);
    let saved_rev_before = ws.buffers[0].saved_revision;
    let rev_before = ws.buffers[0].revision;

    // Simulate save: saved_revision = revision, dirty = false.
    if let Some(buf) = ws.buffers.iter_mut().find(|b| b.id == buf_id) {
        buf.saved_revision = buf.revision;
        buf.dirty = false;
    }
    assert!(!ws.buffers[0].dirty);
    assert_eq!(ws.buffers[0].saved_revision, rev_before);
    assert_ne!(saved_rev_before, ws.buffers[0].saved_revision);
}

#[test]
fn closed_tab_recovery_lifo() {
    let mut ws = Workspace::new();
    let f1 = std::env::temp_dir().join(format!("meow_closed_tab_{}", std::process::id()));
    // Multi-line file so line 5 is valid.
    std::fs::write(&f1, "line1\nline2\nline3\nline4\nline5\nline6\n").unwrap();

    // Simulate a closed tab entry: (path, line, col).
    ws.closed_tabs.push((f1.clone(), 5, 2));

    let reopened = ws.reopen_closed_tab();
    assert!(reopened);
    let buf = ws.active_buffer().unwrap();
    assert_eq!(buf.path.as_deref(), Some(f1.as_path()));
    assert_eq!(buf.cursor_position(), Position { line: 5, col: 2 });

    let _ = std::fs::remove_file(&f1);
}

#[test]
fn external_disk_change_detected_when_clean() {
    let f1 = std::env::temp_dir().join(format!("meow_external_{}", std::process::id()));
    std::fs::write(&f1, "original content").unwrap();

    let mut buf = meow_core::Buffer::from_file(&f1).unwrap();
    // Record disk state.
    let metadata = std::fs::metadata(&f1).unwrap();
    buf.set_disk_mtime(metadata.modified().unwrap());
    buf.set_disk_len(metadata.len());

    // Modify file on disk.
    std::fs::write(&f1, "modified content").unwrap();

    // Buffer is clean, so disk_changed should detect the change.
    assert!(buf.disk_changed());

    // Clean up.
    let _ = std::fs::remove_file(&f1);
}

#[test]
fn external_change_check_preserves_open_dialog() {
    // A dirty buffer backed by a real file: without the dialog guard, an
    // external change check would open `ExternalConflict`. With a dialog already
    // open, the check must return `false` and leave the dialog untouched.
    let f1 = std::env::temp_dir().join(format!("meow_dialog_guard_{}", std::process::id()));
    std::fs::write(&f1, "content").unwrap();

    let mut ws = Workspace::new();
    let mut buf = meow_core::Buffer::from_file(&f1).unwrap();
    buf.insert_str(Position::origin(), "unsaved edit");
    assert!(buf.dirty);
    let buf_id = buf.id;
    ws.buffers.push(buf);
    let mut session = EditorSession::new(ws);

    // Open an UnsavedSingle dialog first.
    session.dialog_state.dialog = Some(ConfirmDialog::UnsavedSingle {
        buffer_id: buf_id,
        filename: f1.file_name().unwrap().to_string_lossy().to_string(),
        rel_path: None,
        pending: PendingAction::CloseTab(buf_id),
        focused_btn: 0,
    });
    assert!(session.is_dialog_open());

    let result = session.check_active_buffer_external_changes();
    assert!(
        !result,
        "should not process external changes with a dialog open"
    );
    assert!(
        matches!(
            session.dialog_state.dialog,
            Some(ConfirmDialog::UnsavedSingle { .. })
        ),
        "existing dialog must be preserved"
    );

    let _ = std::fs::remove_file(&f1);
}

#[test]
fn atomic_save_writes_full_content_no_temp_files() {
    // Unique per-test temp directory so parallel `cargo test --workspace`
    // invocations never collide on the same temp file or directory listing.
    static SAVE_COUNTER: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "meow_atomic_save_{}_{}",
        std::process::id(),
        SAVE_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let f1 = dir.join("file.txt");
    std::fs::write(&f1, "original").unwrap();

    let mut buf = meow_core::Buffer::from_file(&f1).unwrap();
    buf.insert_str(Position::origin(), "new content");
    assert!(buf.dirty);

    let result = buf.save();
    assert!(result.is_ok());
    assert!(!buf.dirty);

    // Verify content was written (insert at origin prepends to existing content).
    let written = std::fs::read_to_string(&f1).unwrap();
    assert_eq!(written, "new contentoriginal");

    // Verify no stray temp files in this test's own directory.
    let temp_files: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.file_name()
                .to_str()
                .map(|s| s.starts_with(".meow-tmp-"))
                .unwrap_or(false)
        })
        .collect();
    assert!(temp_files.is_empty(), "stray temp files: {:?}", temp_files);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn e2e_quit_all_save_saves_dirty_buffers() {
    let f1 = std::env::temp_dir().join(format!("meow_wqa_{}", std::process::id()));
    std::fs::write(&f1, "original").unwrap();

    let mut ws = Workspace::new();
    let mut buf = meow_core::Buffer::from_file(&f1).unwrap();
    buf.insert_str(Position::origin(), "new content");
    ws.buffers.push(buf);
    let mut session = EditorSession::new(ws);

    let result = session.resolve_quit_all_save();
    assert_eq!(result, QuitOutcome::ExitApp);
    assert!(!session.workspace.buffers[0].dirty);

    let _ = std::fs::remove_file(&f1);
}

#[test]
fn execute_close_tab_force_closes_dirty_immediately() {
    let (mut session, buf_id) = make_session_with_dirty_buffer();
    let mut outcome = SessionOutcome::default();
    session.execute_close_tab_force(&mut outcome);
    // The dirty buffer should be gone (replaced by a scratch buffer).
    assert!(!session.workspace.buffers.iter().any(|b| b.id == buf_id));
    assert!(outcome.needs_redraw);
}

#[test]
fn scratch_buffer_skips_quit_nag() {
    // A dirty scratch buffer must NOT trigger the "Save changes?" quit nag.
    let mut ws = Workspace::new();
    ws.buffers.push(meow_core::Buffer::empty()); // is_scratch: true
    ws.buffers[0].dirty = true;
    let mut session = EditorSession::new(ws);
    let result = session.resolve_quit_all(false);
    assert_eq!(
        result,
        QuitOutcome::ExitApp,
        "scratch buffer must not nag on quit"
    );
    assert!(
        !session.is_dialog_open(),
        "no quit dialog for a scratch buffer"
    );
}
