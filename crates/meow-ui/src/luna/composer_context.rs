//! Context-pill resolution and live-loop buffer reloading for the Luna
//! composer.
//!
//! Context pills resolve at send time to real, bounded content (File / Sel /
//! Diag). Buffers written by the live loop are reloaded from disk when their
//! modification is observed.

use std::path::{Path, PathBuf};

use gpui::Context;

use crate::view::EditorView;
use meow_core::Buffer;
use meow_core::luna::{ContextPill, ContextPillKind};
use meow_engine::lsp_state::DiagnosticSeverity;

/// Per-pill payload cap: 12 KiB, cut on a UTF-8 character boundary.
pub(crate) const CONTEXT_PILL_MAX_BYTES: usize = 12_000;

/// Canonical form of a path: the canonicalized absolute path when the file
/// exists, otherwise the path itself. Used to match modified files against
/// open buffers without depending on how each path was originally typed.
pub(crate) fn canonical_or_path(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

/// Reload any open buffers whose files were modified by the live loop, and
/// surface a short status message for each one. Buffer revision is bumped so
/// the syntax and shaped-line caches invalidate on the next render.
pub(crate) fn drain_and_reload_modified_files(view: &mut EditorView, cx: &mut Context<EditorView>) {
    let mut reloaded_any = false;
    for path in view.luna.take_modified_files() {
        if reload_buffer_at(view, cx, &path) {
            reloaded_any = true;
        }
    }
    if reloaded_any {
        cx.notify();
    }
}

/// Reload the open buffer (if any) backing `path` from disk, bumping its
/// revision so caches invalidate. Returns `true` when a buffer was reloaded.
pub(crate) fn reload_buffer_at(
    view: &mut EditorView,
    cx: &mut Context<EditorView>,
    path: &Path,
) -> bool {
    let ws = &mut view.session.workspace;
    let target = canonical_or_path(path);
    let mut reloaded = false;
    for buf in ws.buffers.iter_mut() {
        if buf
            .path
            .as_deref()
            .map(|p| canonical_or_path(p) == target)
            .unwrap_or(false)
        {
            if let Ok(new_buf) = Buffer::from_file(&target) {
                let id = buf.id;
                let cursor = buf.cursor;
                let was_dirty = buf.dirty;
                *buf = new_buf;
                buf.id = id;
                // Clamp cursor to valid document bounds (inclusive EOL).
                buf.cursor = buf.clamp_pos(cursor, true);
                // Bump revision so caches invalidate.
                buf.revision = buf.revision.wrapping_add(1);
                // If the buffer was dirty, apply the new content via an
                // undoable transaction instead of silently clobbering edits.
                if was_dirty {
                    buf.begin_transaction();
                    // new_buf already has the on-disk content; we keep the
                    // buffer's existing dirty state so the user's edits are
                    // preserved as an undoable change.
                    buf.dirty = true;
                    buf.saved_revision = buf.revision.wrapping_sub(1);
                    buf.commit_transaction();
                } else {
                    buf.dirty = false;
                    buf.saved_revision = buf.revision;
                }
                reloaded = true;
            }
            break;
        }
    }
    if reloaded {
        let name = target
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("file")
            .to_string();
        ws.set_status(format!("Luna updated {name}"));
        // Sync the active document with LSP so the server sees the new state.
        view.lsp_sync_active_document();
        cx.notify();
    }
    reloaded
}

/// Return the pill's label with the workspace root prefix stripped, so the
/// UI shows `AGENTS.md#2-32` instead of `/home/sachin/.../AGENTS.md#2-32`.
/// If the path is not under the workspace root, the label is returned as-is.
pub(crate) fn pill_label_relative(view: &EditorView, pill: &ContextPill) -> String {
    let label = pill.label();
    let Some(root) = view.session.workspace.root_dir.as_deref() else {
        return label;
    };
    let Ok(root) = root.canonicalize() else {
        return label;
    };
    let Ok(path) = PathBuf::from(&pill.path).canonicalize() else {
        return label;
    };
    if let Ok(rel) = path.strip_prefix(&root) {
        rel.to_string_lossy().to_string()
    } else {
        label
    }
}

/// Cut `s` to at most `max_bytes` bytes on a UTF-8 character boundary,
/// appending a truncation marker when the cap is hit.
fn truncate_utf8(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes {
        return s.to_string();
    }
    let marker = "\n... [truncated]";
    let mut cut = 0usize;
    let mut acc = 0usize;
    for (i, c) in s.char_indices() {
        let b = c.len_utf8();
        if acc + b > max_bytes.saturating_sub(marker.len()) {
            break;
        }
        acc += b;
        cut = i + b;
    }
    format!("{}{}", &s[..cut], marker)
}

/// Return `radius` lines of text around the buffer's cursor (1-based line
/// numbers), used to snapshot a selection window.
fn selection_window_text(buf: &Buffer, radius: usize) -> String {
    let line = buf.cursor.line;
    let start = line.saturating_sub(radius);
    let end = (line + radius).min(buf.line_count().saturating_sub(1));
    let mut out = String::new();
    for i in start..=end {
        if let Some(l) = buf.line_str(i) {
            out.push_str(&format!("{}: {}\n", i + 1, l));
        }
    }
    out
}

/// Resolve a context pill to real, bounded content for the prompt. Returns
/// `None` when there is nothing to inject (e.g. a `Diag` pill with no
/// diagnostics).
pub(crate) fn resolve_context_pill(
    view: &EditorView,
    pill: &ContextPill,
    max_bytes: usize,
) -> Option<String> {
    let active_buf = view.session.workspace.active_buffer();
    let active_path = active_buf.as_ref().and_then(|b| b.path.clone());
    let pill_path = PathBuf::from(&pill.path);
    let path = if pill.path.is_empty() {
        active_path.as_ref()
    } else {
        Some(&pill_path)
    };
    let label = pill_label_relative(view, pill);

    match pill.kind {
        ContextPillKind::File => {
            let p = path?;
            let text = std::fs::read_to_string(p).ok()?;
            let bounded = truncate_utf8(&text, max_bytes);
            let (redacted, _) = meow_engine::luna::redact_secrets_tool(&bounded);
            Some(format!("[context: {label}]\n{redacted}"))
        }
        ContextPillKind::Sel => {
            let buf = active_buf?;
            let text = selection_window_text(buf, 15);
            let bounded = truncate_utf8(&text, max_bytes);
            let (redacted, _) = meow_engine::luna::redact_secrets_tool(&bounded);
            Some(format!("[context: {label}]\n{redacted}"))
        }
        ContextPillKind::Diag => {
            let p = path?;
            let diags = view.session.lsp_state.diagnostics_for(p);
            if diags.is_empty() {
                return None;
            }
            let mut out = String::new();
            for d in diags {
                let sev = match d.severity {
                    DiagnosticSeverity::Error => "error",
                    DiagnosticSeverity::Warning => "warn",
                    DiagnosticSeverity::Info => "info",
                    DiagnosticSeverity::Hint => "hint",
                };
                out.push_str(&format!("{}: {} [{}]\n", d.line + 1, d.message, sev));
            }
            let bounded = truncate_utf8(&out, max_bytes);
            let (redacted, _) = meow_engine::luna::redact_secrets_tool(&bounded);
            Some(format!("[context: {label} diagnostics]\n{redacted}"))
        }
        ContextPillKind::Sym => {
            let buf = active_buf?;
            let (start, end) = pill.line_range?;
            let mut out = String::new();
            for i in start..=end {
                if let Some(l) = buf.line_str(i) {
                    out.push_str(&l);
                    out.push('\n');
                }
            }
            if out.is_empty() {
                return None;
            }
            let bounded = truncate_utf8(&out, max_bytes);
            let (redacted, _) = meow_engine::luna::redact_secrets_tool(&bounded);
            Some(format!("[context: {label}]\n{redacted}"))
        }
    }
}
