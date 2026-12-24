# meow CHANGELOG

All notable changes to meow are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/), and this
project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- **Breadcrumbs bar**: compact 22px path + enclosing-symbol strip beneath the tab bar (`dir › subdir › file.rs › [fn] symbol_name`). Clicking the filename copies the workspace-relative path; clicking the symbol opens Go-to-Symbol. Hidden in Zen Mode and on the Home Screen. Toggle via "View: Toggle Breadcrumbs" in the Command Palette. Default enabled. (`breadcrumbs_bar.rs`, `meow_core::breadcrumbs`)
- **Pure-Rust bracket matcher** (`meow_core::brackets`): `find_matching_bracket` / `find_adjacent_bracket_match` with `()` `[]` `{}` recognition, string/comment skipping, 2000-line scan cap. `%` motion wired to the Vim engine; active-pair highlight painted on the editor canvas (`canvas_brackets.rs`).
- **Indentation detection & conversion** (`meow_core::indent_detection`): `detect_indent` (Spaces/Tabs with width, GCD-based width estimation), `convert_indentation` (bidirectional Spaces↔Tabs), `status_label`. Status-bar indentation cell (`Spaces: 4` / `Tabs: 4`) that cycles on click. Palette commands: "Edit: Convert Indentation to Spaces (4/2)", "Edit: Convert Indentation to Tabs".
- **Column ruler** (`Alt+R`): cycles `None → 80 → 100 → 120 → None`, drawn as a crisp 1px vertical guide in the editor canvas.
- **Luna +Sym context pill**: attaches the enclosing symbol at the cursor (name + line range + source snippet capped at 160 lines) as a `Sym` context pill. Falls back gracefully with "No enclosing symbol at cursor" status when no symbol is found.
- **Luna `/explain` slash command**: attaches the current selection or enclosing symbol and asks Luna for a concise technical explanation.
- **Luna composer prompt history** (`meow_core::prompt_history`): Up/Down navigate up to 50 recent non-empty prompts with consecutive deduplication, draft preservation on first Up, and draft restore when Down runs past the newest entry.

### Changed

- `view_input_extra.rs` LOC debt cleared: extracted `view_input_shortcuts.rs`, `view_input_shortcuts_nav.rs` (all global chord handlers), reducing the file from 301 to 38 LOC.
- `view_palette_actions.rs` reduced by extracting `view_palette_actions_view.rs` (view/config/help command handlers).
- Canvas text-row painting extracted to `canvas_painting::paint_text_rows`.
- `brackets`, `breadcrumbs`, `indent_detection` tests moved to integration test files to keep source modules under the 300 LOC cap.

## [1.1.0] - 2026-12-24

### Added

- **Zen Mode**: F11 toggle that hides all chrome (rail, sidebars, Luna dock, drawer, minimap) and centers the canvas; restores exact prior visibility on exit. `toggle_zen_mode` + "View: Toggle Zen Mode (F11)" palette command.
- **Font zoom**: Ctrl+= / Ctrl+- / Ctrl+0 adjusts code font size within 10–26 px with instant cell/canvas recalculation.
- **Git branch switcher**: Ctrl+Shift+B opens a bottom branch picker; "Git: Switch Branch" palette command.
- **Git stash**: "Git: Stash Changes" / "Git: Pop Stash" palette commands.
- **Code snippets**: "Edit: Insert Snippet" palette command with picker.
- **LF/CRLF toggle**: status-bar line-ending cell with detection.

### Changed

- `view_input_extra.rs` refactored into chord-handler submodules.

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
