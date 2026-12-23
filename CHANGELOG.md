# meow CHANGELOG

All notable changes to meow are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/), and this
project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- **Line manipulation ops**: `Alt+Up`/`Alt+Down` move the current line or selection up/down; `Shift+Alt+Down` duplicates the current line or range down; `:sort` sorts the selected range lexicographically. All applied as single undoable transactions in pure `meow-core` (`line_ops.rs`), zero VimEngine involvement.
- **Command Palette**: "Edit: Sort Lines" (`:sort`) command.
- **Luna custom slash commands**: `.meow/commands/*.md` prompt templates are auto-discovered; typing `/<name> <args>` expands `{{args}}` and `{{file}}` placeholders and sends the rendered prompt as a Luna turn in Controlled mode.
- **Automatic secret redaction**: `meow-luna` redacts leaked API keys and tokens (`nvapi-`, `sk-ant-`, `sk-`, `AIza`, `ghp_`, `github_pat_`, `gho_`, `AKIA`, `xoxb-`, `xoxp-`) to `[REDACTED_SECRET]` in all tool outputs fed back to the remote LLM (`read_file`, `search_workspace`, `run_verification`) and in persisted `.meow/sessions/*.json` files.
- **Visual QA scenarios 34–36**: `command_runner`, `keybindings_sheet`, `ws_symbols` deterministic `MEOW_QA_ACTION` hooks for end-to-end screenshot verification.

### Changed

- `view_editing.rs` line move/duplicate implementations now delegate to `meow_core::line_ops` (pure logic) via `view_line_ops.rs`, removing duplicated inline rope manipulation.

## [1.0.0] - 2026-12-23

### Editor Core & Neovim Parity

- Native Vim modal engine: Normal / Insert / Visual / VisualLine / Replace / Command / Explorer / FilePicker / LiveGrep modes, verified against `nvim --headless` oracle (109/109 parity cases).
- Transactional undo/redo grouped per change, `.` dot-repeat with count override, Neovim register semantics.
- Viewport scroll (`zz`/`zt`/`zb`/`Ctrl-e`/`Ctrl-y`/`H`/`M`/`L`) with sticky `desired_col`.
- Floating 3-panel UI: activity rail, collapsible file explorer, main canvas with soft wrap, line numbers, relative line numbers, minimap.
- 11 themes (Catppuccin Mocha, One Dark Pro, Dracula, Tokyo Night Storm, GitHub Dark, Nord, Gruvbox Dark, Rosé Pine Moon, GitHub Light, Solarized Light, Meow Midnight) plus VS Code `.json` theme import.
- Nerd Font defaults with dynamic font size and line height.
- Lazy `.meow/` workspace ecosystem (`config.toml`, `tasks.toml`, `keymaps.toml`, `ignore`).
- XDG session state at `~/.local/state/meow/` — never inside the repo.
- Built-in Neovim Tutor (Lessons 0–7).

### Navigation

- Fuzzy Finder: workspace-relative path matching, MRU file integration.
- Go-to-Symbol in File (`Ctrl+Shift+O`) and Go-to-Symbol in Workspace (`Ctrl+T`) — pure-Rust symbol extraction, bottom-anchored Command Sheet.
- Jump List & Marks (`Ctrl+O`/`Ctrl+I`, `m<char>`/`'<char>`).
- Tab History (`Ctrl+Shift+T` reopen at last cursor position, 16-entry stack), `Ctrl+Tab`/`Ctrl+Shift+Tab` wraparound cycling.
- Close Other Tabs / Close Saved Tabs (Command Palette).
- Recent Workspaces switcher (`Ctrl+Shift+R`), session restore on switch.
- Vertical Split (`Ctrl+\`).

### Editing

- Find & Replace overlay (`Ctrl+H`), Workspace Replace.
- Code folding (`za`/`zc`/`zo`/`zM`/`zR`), comment toggle (`Ctrl+/`), smart pairs.
- Line move/duplicate/sort (Alt+Up/Alt+Down/Shift+Alt+Down/:sort).
- Line ops applied as single undoable transactions.

### LSP (`meow-lsp`)

- Pure-Rust 12-language LSP client (JSON-RPC 2.0 over stdio, zero `gpui`/`tokio`/`rmpv`/`nvim`).
- Diagnostics, completion, hover, signature help, rename, format.
- Problems drawer with 1-click "Fix with Luna".

### Luna AI Agent (`meow-luna`)

- BYOK: NVIDIA NIM (`nvidia/nemotron-3.5-super-vl-120b-a12b` multimodal vision), OpenAI-compatible, Anthropic, Gemini, Ollama.
- Native tool-calling SSE across all providers.
- Controlled Mode: Question Gate, Plan DAG, Multi-Agent Locks, Anti-Slop Watchdog, PendingDiff approval, Atomic Undo Edit.
- Inline Quick-Edit (`Ctrl+K`), Luna Dock (`Ctrl+L`), Slash commands + custom `.meow/commands/*.md`, `@file` mentions.
- `.meow/rules.md` / `AGENTS.md` auto-loading project rules with clickable Rules badge in the composer.
- Async local Hybrid RAG (BM25 + vectors).
- SessionStore history + Markdown export.
- Automatic secret redaction guard (see above).

### Git & Developer Tools

- Git diff gutter (`+`/`~`/`-`), `]c`/`[c` navigation.
- Source Control sidebar (`Ctrl+Shift+G`) + Luna commit drafter.
- Git Blame (`gb`) & Hunk Preview (`gp`).
- Bottom Command Runner (`Ctrl+\``) with `Send to Luna` CTA.
- Workspace TODOs drawer (`TODO:`/`FIXME:`/`HACK:`/`BUG:` tags).
- Arch AUR PKGBUILD and AppImage packaging.

### CLI

- `meow [file:line:col]` — open file at position.
- `meow .` — open workspace with explorer sidebar.
- `meow` — Home Screen.

---

## [0.9.0] - 2026-11-30

### Added

- Auto-loaded project rules (`.meow/rules.md` / `AGENTS.md`).
- Native `.diff`/`.patch` syntax highlighting.
- Save whitespace hygiene, active indent guide.
- Lightweight fs/git workspace watcher.

### Changed

- Enforced strict six-crate boundary.

---

## [0.8.0] - 2026-11-15

### Added

- Comment toggle and smart pairs.
- Cross-file jump list.
- Luna slash commands and `@file` mentions.
- F1 keybindings sheet.

---

Below this line, releases are older and not maintained in this changelog.
