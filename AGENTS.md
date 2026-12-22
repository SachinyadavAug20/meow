# meow — Agent Conventions

This file codifies the project's crate boundaries, file-size rules, and required
verification commands. All agents must follow these rules when modifying the
codebase.

## Crate boundaries (strict)

The workspace has six crates with a strict layered dependency rule: **every
dependency must point inward only**.

```
meow-app   (wiring only; main.rs)
    └─ depends on meow-core, meow-engine, meow-ui, meow-luna, gpui
meow-ui    (gpui rendering: EditorView, canvas, overlays, theme)
    └─ depends on meow-core + meow-engine + gpui
meow-engine (vim engine + workspace + Luna engine)
    └─ depends on meow-core only
meow-core  (pure data model, ZERO gpui)
    └─ depends on ropey, thiserror only

meow-lsp   (pure-Rust 12-language LSP client, standalone)
    └─ depends on lsp-types, url, serde, serde_json, ureq (ZERO gpui/tokio/rmpv/nvim)
meow-luna  (Luna BYOK AI agent: providers, loop runner, tools, RAG, standalone)
    └─ depends on serde, serde_json, ureq (ZERO gpui/tokio/rmpv/nvim)
```

**Hard rule:** ZERO `gpui`, `tokio`, `rmpv`, or `nvim` imports in
`meow-core`, `meow-engine`, `meow-lsp`, or `meow-luna`.

- **meow-core**: `Buffer`, `Position`, `Mode`, `EditorCommand`, `Language`,
  `HighlightSpan`, `TokenKind`, `SyntaxHighlighter`, undo/redo, cursor motion.
  No `gpui` imports whatsoever.
- **meow-engine**: `VimEngine`, `Workspace`, `Highlighter` adapter, `LunaEngine`.
  Imports `meow-core` only. No `gpui`.
- **meow-ui**: `EditorView`, `EditorCanvas`, theme, tab bar, sidebar, status
  bar, overlays, keymap. Imports `meow-core` + `meow-engine` + `gpui` (behind
  `gpui` feature).
- **meow-app**: `main.rs` only. Wiring: builds `Workspace`, opens window,
  constructs `EditorView`. No editor logic.
- **meow-lsp**: `LspManager`, `LspClient`, transport, registry, types. A
  pure-Rust 12-language LSP client over stdio. No `gpui`, `tokio`, `rmpv`,
  `nvim`.
- **meow-luna**: `LlmProvider` implementations (OpenAI-compatible / NVIDIA NIM,
  Anthropic, Gemini, Ollama), `AgentLoopRunner`, `ToolExecutor`, RAG index,
  session store. Provider-agnostic BYOK AI agent. No `gpui`, `tokio`, `rmpv`,
  `nvim`.

## File-size rule

**Target:** `<= 250 LOC` per production `.rs` file.
**Hard cap:** `300 LOC` per production `.rs` file.

Enforce by splitting oversized modules into single-responsibility files:

- `meow-ui/src/` — `view.rs` (<= 180 LOC coordinator), `canvas.rs` (paint
  coordinator), `canvas_painting.rs` (row/quad/run helpers), `tab_bar.rs`,
  `sidebar.rs`, `status_bar.rs`, `overlays.rs`, `keymap.rs`, `theme.rs`.
- `meow-engine/src/` — `vim/mod.rs` + `vim/{normal,insert,visual,command,search,replace,file_picker,leader,motions,operators}.rs`,
  `workspace.rs` + `workspace_commands.rs`, `syntax.rs`.
- `meow-core/src/` — `buffer.rs` + `buffer_cursor.rs` + `language.rs` +
  `undo.rs` + `syntax/mod.rs` + `syntax/{rust,toml,ts_js,python,go,json,markdown}.rs`,
  `command.rs`, `mode.rs`, `position.rs`, `engine.rs`, `action.rs`, `error.rs`,
  `event.rs`, `key_input.rs`, `plugin.rs`.
- `meow-luna/src/` — keep each provider, tool, loop-runner, and media module
  under the cap; extract cohesive helper submodules (e.g.
  `provider_openai_tools.rs`) rather than growing a single file.

Verify no file exceeds 300 LOC:

```sh
find crates -name '*.rs' -exec wc -l {} + | sort -n | awk '$1 > 300'
```

## Design tokens

- **Sharp 0px grid:** ALL surfaces/buttons/pills use `.rounded_none()`.
- **Zero decorative animations.**

## Required verification commands

All must pass with **zero warnings** before committing:

```sh
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build -p meow-app
```

## Other rules

- No `git push`, `git remote`, or `gh` CLI commands (local commits only).
- `Buffer::line_str()` must never return text containing `\n` or `\r`
  (`trim_end_matches(['\r', '\n'])`).
- Every call to `window.text_system().shape_line(...)` must defensively strip
  `\r`/`\n`, ensure `TextRun` byte lengths sum to the sanitized string length,
  and skip `shape_line` on empty strings.

## Self-Test & Repair Loop (mandatory)

Every agent working on this repo must run the full QA loop before considering
their work complete:

```
./scripts/qa.sh
```

The script runs, in order:
1. `cargo fmt --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace` (unit tests, Vim Tutor E2E, feature E2E, and the
   2,000-step invariant fuzzer)
4. `cargo build -p meow-app`
5. LOC audit: every file under `crates/*/src/` must be <= 300 LOC

If anything fails, the agent must:
1. Fix the failure (compiler error, clippy warning, test failure, LOC
   violation, etc.).
2. Add a regression test for the bug that was found (in
   `crates/meow-engine/tests/`) so it cannot regress silently.
3. Re-run `./scripts/qa.sh` until it exits 0 cleanly.

Only after `./scripts/qa.sh` exits 0 may the agent commit. Local commits only:
no `git push`, `git remote`, or `gh` CLI commands.
