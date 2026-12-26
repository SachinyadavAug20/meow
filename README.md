<div align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="docs/screenshots/meow-logo-light.svg" />
    <img src="docs/screenshots/meow-logo.svg" width="340" alt="meow" />
  </picture>
  <p align="center"><b>Code with intention.</b></p>
  <p align="center">
    <a><img src="https://img.shields.io/badge/Rust-1.87+-8A2BE2?style=for-the-badge&logo=rust" alt="Rust"/></a>
    <a><img src="https://img.shields.io/badge/GPUI-0.2-blue?style=for-the-badge" alt="GPUI"/></a>
    <a><img src="https://img.shields.io/badge/Neovim%20Oracle-109%2F109-brightgreen?style=for-the-badge" alt="Neovim Oracle"/></a>
    <a><img src="https://img.shields.io/badge/Tests-1%2C235%20Passing-brightgreen?style=for-the-badge" alt="Workspace Tests"/></a>
    <a><img src="https://img.shields.io/badge/6--crate%20V9.0-purple?style=for-the-badge" alt="Architecture"/></a>
    <a><img src="https://img.shields.io/badge/License-MIT-green?style=for-the-badge" alt="MIT License"/></a>
  </p>
  <p align="center">
    <a href="#overview">Overview</a> ·
    <a href="#screenshots">Screenshots</a> ·
    <a href="#features">Features</a> ·
    <a href="#luna-ai-agent-byok">Luna AI Agent (BYOK)</a> ·
    <a href="#quick-start">Quick Start</a> ·
    <a href="#keybindings">Keybindings</a> ·
    <a href="#configuration">Configuration</a> ·
    <a href="CONTRIBUTING.md">Contributing</a> ·
    <a href="LICENSE">License</a>
  </p>
</div>

---

## Overview

**meow** is a minimal, zero-bloat, native GUI text editor written in pure Rust using [GPUI](https://gpui.rs) for GPU-accelerated 120 FPS rendering. It delivers full Neovim-modal fidelity (verified against a `nvim --headless` oracle covering 109/109 parity cases across 1,235 workspace tests) with a 127 ms cold start, zero Electron, and a strict six-crate modular architecture (`<= 300 LOC` hard ceiling per `.rs` file).

Designed as a daily-driver editor for developers who want a distraction-free, keyboard-first experience: a sharp 0px floating 3-panel shell (activity rail, file explorer, source control, split editor panes), unified `FocusStack` layer routing, non-blocking bottom-right toast stack, smart Nerd Font + UI sans pairing, soft line wrap, minimap, async multicore live grep, fuzzy finder, and 11 curated themes including VS Code `.json` theme import. Configuration lives in a lazy `.meow/` workspace directory plus a global XDG config — zero repository pollution.

The editor ships with `meow-lsp`, a pure-Rust 12-language LSP client, and `meow-luna`, a BYOK AI agent powered by NVIDIA NIM (Nemotron 3.5 Super VL), OpenAI-compatible endpoints, Anthropic, Gemini, and key-less Ollama — featuring a 50–50 dock split, OpenCode-style inline tool summaries, `@file` mention autocomplete, Skills Marketplace, context pills, async local Hybrid RAG, and atomic `PendingDiff` approval with one-command undo.

---

## Screenshots

<p align="center">
  <img src="docs/screenshots/editor_dark.png" width="700" alt="Editor — Meow Midnight" />
</p>

<table>
  <tr>
    <td><b>Home Screen</b></td>
    <td><b>Editor — GitHub Light</b></td>
    <td><b>Live Grep</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/home.png" width="220" alt="Home Screen"/></td>
    <td><img src="docs/screenshots/editor_light.png" width="220" alt="Editor Light Theme"/></td>
    <td><img src="docs/screenshots/live_grep.png" width="220" alt="Live Grep"/></td>
  </tr>
  <tr>
    <td><b>Theme Picker</b></td>
    <td><b>Command Palette</b></td>
    <td><b>Home Explorer</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/theme_picker.png" width="220" alt="Theme Picker"/></td>
    <td><img src="docs/screenshots/command_palette.png" width="220" alt="Command Palette"/></td>
    <td><img src="docs/screenshots/home_explorer.png" width="220" alt="Home Explorer"/></td>
  </tr>
  <tr>
    <td><b>Markdown Preview</b></td>
    <td><b>Image Preview</b></td>
    <td><b>Binary Preview</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/markdown_preview.png" width="220" alt="Markdown Preview"/></td>
    <td><img src="docs/screenshots/image_preview.png" width="220" alt="Image Preview"/></td>
    <td><img src="docs/screenshots/binary_preview.png" width="220" alt="Binary Preview"/></td>
  </tr>
  <tr>
    <td><b>Luna Dock</b></td>
    <td><b>Luna Diff Review</b></td>
    <td><b>Luna Plan & Agents</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/luna_dock.png" width="220" alt="Luna Dock"/></td>
    <td><img src="docs/screenshots/28_luna_diff.png" width="220" alt="Luna Diff Review"/></td>
    <td><img src="docs/screenshots/23_luna_plan.png" width="220" alt="Luna Plan"/></td>
  </tr>
  <tr>
    <td><b>Split Editor</b></td>
    <td><b>Source Control</b></td>
    <td><b>Problems & LSP</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/30_split_editor.png" width="220" alt="Split Editor"/></td>
    <td><img src="docs/screenshots/33_git_panel.png" width="220" alt="Source Control"/></td>
    <td><img src="docs/screenshots/31_problems_drawer.png" width="220" alt="Problems Drawer"/></td>
  </tr>
  <tr>
    <td><b>Luna Tool Traces</b></td>
    <td><b>Luna @File Picker</b></td>
    <td><b>Luna Skills Marketplace</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/37_luna_chat_trace.png" width="220" alt="Luna Tool Traces"/></td>
    <td><img src="docs/screenshots/38_luna_mention.png" width="220" alt="Luna File Mention"/></td>
    <td><img src="docs/screenshots/39_luna_skills.png" width="220" alt="Luna Skills"/></td>
  </tr>
  <tr>
    <td><b>LSP Hover</b></td>
    <td><b>Find & Replace</b></td>
    <td><b>Luna Light Theme</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/17_lsp_hover.png" width="220" alt="LSP Hover"/></td>
    <td><img src="docs/screenshots/29_find_replace.png" width="220" alt="Find and Replace"/></td>
    <td><img src="docs/screenshots/27_luna_light.png" width="220" alt="Luna Light Theme"/></td>
  </tr>
</table>

Screenshots are auto-regenerated silently via isolated Hyprland headless capture (`python3 scripts/visual_qa.py --sync-docs`), and a clean 1080p silent launch demo can be rendered via `python3 scripts/record_demo_headless.py`.

---

## Features

| Feature | Description |
|---------|-------------|
| **Native Vim modal engine** | Normal / Insert / Visual / Command / Explorer / FilePicker / LiveGrep modes, verified against `nvim --headless` oracle (109/109 parity cases). Transactional undo/redo grouped per change, `.` dot-repeat with count override, Neovim register semantics (`"0` yank-only, `"_` black-hole, `"a`-`"Z` append). |
| **Viewport scroll** | `zz`/`zt`/`zb`/`Ctrl-e`/`Ctrl-y`/`H`/`M`/`L` viewport commands with sticky `desired_col` (`curswant`) preserved across blank/short lines. |
| **Floating 3-panel UI** | Activity rail, collapsible file explorer, and main canvas with soft wrap, line numbers, relative line numbers, and minimap. |
| **Async multicore Live Grep** | Filesystem walk + scan runs off the UI thread on GPUI's background executor with Rayon parallelism; debounced, never blocks rendering. |
| **Fuzzy Finder** | Workspace-relative path matching so `ui/view` finds `crates/meow-ui/src/view.rs`; MRU file integration on the Home Screen. |
| **Official language icons** | Brand-accurate 24×24 SVG glyphs for 35+ languages and 20+ file types, rendered crisply at 14–16px in Explorer, Tab Bar, Breadcrumb, and Status Bar. |
| **11-Theme Engine** | Catppuccin Mocha, One Dark Pro, Dracula, Tokyo Night Storm, GitHub Dark, Nord, Gruvbox Dark, Rosé Pine Moon, GitHub Light, Solarized Light, Meow Midnight. Plus VS Code `.json` theme import and per-channel overrides. |
| **Nerd Font + UI Sans pairing** | Auto-detects JetBrainsMono Nerd Font (`code_font`) paired cleanly with system UI sans (`ui_font`) across menus, prose, and Markdown previews, with dynamic zoom (`Ctrl+=/-/0`). |
| **Unified `FocusStack` layer system** | Typed LIFO layer stack (`Editor`, `SplitSecondary`, `GitCommit`, `CommandRunner`, `ProblemsDrawer`, `LunaChat`, `LunaMention`, `LunaSkillsSearch`, `Modal`, `Dialog`). Active-layer status pill, 2px active-pane focus bar, and solid vs. 1px hollow editor cursor eliminate focus ambiguity. |
| **Bottom-right Toast Stack** | Non-blocking `.rounded_none()` notifications (`Info`, `Success`, `Warning`, `Error`) with 2px semantic left stripe, clickable `×` dismiss, and 4s auto-expire for save errors, git commits, LSP crashes/restarts, and clipboard copies. |
| **Zero-interruption Headless Visual QA** | Isolated Hyprland virtual output (`meow-qa`) captures 30+ Dark/Light scenarios silently via `grim` with zero focus steal, paired with `scripts/record_demo_headless.py` for silent 1080p demo assembly. |
| **Lazy `.meow/` ecosystem** | Workspace-scoped `config.toml`, `tasks.toml`, `keymaps.toml`, `ignore` created only on explicit user action; global config at `~/.config/meow/config.toml`. |
| **XDG session state** | MRU files and last workspace in `~/.local/state/meow/state.toml` — never inside the repo. |
| **Built-in Neovim Tutor** | Full interactive tutor (Lessons 0–7) accessible via `<Space>T` or `:tutor`. |
| **Pure-Rust 12-language LSP** | `meow-lsp` speaks JSON-RPC 2.0 over stdio to `rust-analyzer`, `clangd`, `gopls`, `pyright`/basedpyright, `typescript-language-server`, `zls`, `lua-language-server`, `bash-language-server`, and VS Code JSON/HTML/CSS servers. Zero `gpui`, `tokio`, `rmpv`, `nvim`. |
| **Recent Workspaces switcher** | `Ctrl+Shift+R` opens a bottom-anchored fuzzy picker of recently-opened workspaces (`~/.config/meow/recent.json`). Switching persists the outgoing session, restores the target workspace's `.meow/session.json`, and records the switch. |
| **Bottom-drawer TODOs tab** | Third drawer tab (Runner | Problems | TODOs) with a pure-Rust workspace scanner for `TODO:`/`FIXME:`/`HACK:`/`BUG:` tags. Colored tag pills, click-to-jump with jump-list history, and a 1-click "Solve with Luna" button that attaches a ±15-line `Sel` context pill and prompts Luna to resolve the comment. |
| **Live Config Hot-Reload** | `:reloadconfig` / `:config reload` / Command Palette "Config: Reload Editor & Luna Config" reloads `meow.toml` and `luna.toml` live without restarting — theme, font, editor options, and Luna profiles/env all take effect immediately. |
| **Strict six-crate boundary** | `meow-core → meow-engine → meow-ui → meow-app`, plus standalone `meow-lsp` and `meow-luna`. `meow-ui` routes all Luna types exclusively through `meow_engine::luna::*` (zero direct `meow-luna` dependency). |
| **Complete push_jump() wiring** | `Ctrl+O`/`Ctrl+I` jump-list back/forward works from every jump source: Live Grep, Problems drawer, Go-to-Symbol, `:line`, Git sidebar, and buffer marks. |
| **Line manipulation ops** | `Alt+Up`/`Alt+Down` move the current line or selection; `Shift+Alt+Down` duplicates; `:sort` sorts the selected range — all as single undoable transactions in pure `meow-core`. |
| **Automatic secret redaction** | Luna redacts leaked API keys/tokens (`nvapi-`, `sk-ant-`, `sk-`, `AIza`, `ghp_`, `AKIA`, `xoxb-`, `xoxp-`), `Authorization: Bearer <token>`, PEM private key blocks, `.env`-style assignments (`API_KEY=`, etc.), and JWTs (`eyJ...`) to `[REDACTED_SECRET]` in all LLM-bound tool outputs, context pills, session exports, and persisted sessions. |

---

## Luna AI Agent (BYOK)

`meow-luna` is the optional BYOK AI agent layered on the editor. Bring your own API key — it works with NVIDIA NIM, OpenAI-compatible endpoints, Anthropic, Gemini, and Ollama.

### Controlled Mode vs. Direct Chat

**Controlled Mode** (default) runs every turn through a strict agent loop:
1. **Question Gate** — clarifying questions block ambiguous requests before any tool runs.
2. **Plan DAG** — the multi-agent coordinator lays out a dependency-ordered plan.
3. **Multi-Agent Locks** — scoped agent execution with concurrency limits (default 2 for 7 GB RAM).
4. **Anti-Slop Watchdog** — scopes edits, enforces the 300 LOC cap, and rejects low-quality output.
5. **PendingDiff approval** — every file edit produces a unified diff you must explicitly accept or reject; nothing is written without your approval.
6. **Atomic Undo Edit** — every accepted edit snapshots pre-edit bytes for one-command restore.

**Direct Chat** is a single-turn stream with zero tool overhead, for quick questions.

### Capabilities

| Capability | Keybinding / Entry |
|------------|--------------------|
| **Inline Quick-Edit** | `Ctrl+K` — open the quick-edit bar, type an instruction, send to Luna in Controlled mode. |
| **Luna Dock** | `Ctrl+L` — open/close the Luna chat dock with the message stream, diff review, plan, and history. |
| **Session History** | `Ctrl+H` — open the Luna dock and show the session-history drawer. |
| **Command Palette** | `Ctrl+P` — "Luna: Toggle Controlled / Direct Chat", "Luna: Open Session History", "Luna: Re-index Workspace RAG", "Luna: Undo Last Edit". |
| **Accept Pending Diff** | `Ctrl+Enter` — accept & write an active `PendingDiff` without touching the mouse. |
| **Context Pills** | `+File`, `+Sel`, `+Sym`, `+Diag` — attach bounded file, selection, enclosing-symbol, or diagnostic context (12 KiB cap). |
| **Custom Slash Commands** | `.meow/commands/*.md` prompt templates auto-discovered; `/<name> <args>` expands `{{args}}`/`{{file}}` and runs in Controlled mode. |
| **Async Hybrid RAG** | Local BM25 + vector index re-indexed in the background (`Luna: Re-index Workspace RAG`). |
| **50–50 Dock & Inline Traces** | `Ctrl+L` opens a crisp 50–50 Luna dock with smooth wheel scrolling, scroll-progress thumb, OpenCode-style single-line inline tool summaries (`+ 1 grep_search, 1 read`), and collapsible Markdown tables/code blocks. |
| **`@file` Mention Picker** | Type `@` in the composer (`UiLayer::LunaMention`) to fuzzy-filter workspace files directly above the input with zero keystroke leaks. |
| **Skills Marketplace** | Dedicated `Skills` tab with isolated search (`UiLayer::LunaSkillsSearch`), 1-click skill install, marketplace pull, and prompt injection. |
| **Providers** | NVIDIA NIM (`nvidia/nemotron-3.5-super-vl-120b-a12b` via `NVIDIA_API_KEY`, with multimodal vision), OpenAI-compatible, Anthropic, Gemini, and key-less local Ollama. |

### Safety

Unapproved diffs are **never** written to disk. Every accepted edit snapshots the pre-edit file contents so `Luna: Undo Last Edit` restores them exactly. Native OpenAI-compatible function calling (`"tools"` + streamed `delta.tool_calls`) is used where the provider supports it, with prompt-injected JSON lines kept as a fallback.

---

## Install

Choose your preferred channel. Prebuilt binaries are published to GitHub
Releases on every `v*` tag via `.github/workflows/release.yml`.

### Quick Install (Linux / macOS) — one line

```bash
curl -fsSL https://raw.githubusercontent.com/SachinyadavAug20/Meow/main/install.sh | sh
```

This downloads the latest release for your OS/arch, verifies SHA256 if
`checksums.txt` is present, and installs `meow` into `~/.local/bin/meow`
(or `$MEOW_INSTALL_DIR`). Make sure `~/.local/bin` is on your `$PATH`.

### Cargo (crates.io)

```bash
cargo install meow-code
```

For instant prebuilt binaries on Linux/macOS, prefer `cargo binstall meow-code`
or the quick-install script above — compiling from source on newer Linux
toolchains requires a local `xattr 0.2.3` patch (gpui → xattr `ENOATTR`
fallback) that is not published on crates.io.

```bash
cargo binstall meow-code
```

### Arch Linux (AUR registration pending)

AUR package push is blocked on account registration. In the meantime, install
via the one-liner script (pulls the `x86_64-unknown-linux-gnu` tarball from
GitHub Releases `v0.1.0`) or build locally:

```bash
curl -fsSL https://raw.githubusercontent.com/SachinyadavAug20/Meow/main/install.sh | sh
```

or

```bash
cd packaging/aur && makepkg -si
```

See `packaging/aur/PKGBUILD`.

### Homebrew

```bash
brew install SachinyadavAug20/tap/meow
```
See `packaging/homebrew/meow.rb`. macOS (arm64 + x86_64) and Linux (x86_64)
are supported.

### From Source

```bash
cargo install --path crates/meow-app --locked --force
```

This builds the release binary and installs it to `~/.cargo/bin/meow`. Make
sure `~/.cargo/bin` is on your `$PATH`, then launch from anywhere:

```bash
# Open a file
meow path/to/file.txt

# Open a workspace (shows file explorer sidebar)
meow .

# Home Screen (no args)
meow
```

### Build from source (without installing)

```bash
cd project
cargo build --release -p meow-code
```

### Run (from source)

```bash
# Open a file
./target/release/meow path/to/file.txt

# Open a workspace (shows file explorer sidebar)
./target/release/meow .

# Home Screen (no args)
./target/release/meow
```

### Prerequisites

- Rust toolchain (1.87+): <https://rustup.rs/>
- Wayland or X11 system libraries on Linux
- A Nerd Font (recommended): JetBrainsMono Nerd Font, Fira Code Nerd Font, or similar

### Refresh Screenshots

```bash
python3 scripts/visual_qa.py --sync-docs
```

---

## Keybindings

| Context | Key | Action |
|---------|-----|--------|
| Home Screen | `e` / `n` | New scratch buffer |
| Home Screen | `f` | Fuzzy file picker |
| Home Screen | `g` | Live grep |
| Home Screen | `t` | Toggle file explorer sidebar |
| Home Screen | `T` | Neovim Tutor |
| Home Screen | `0`–`9` | Open MRU file by index |
| Home Screen | `<Space>` | Leader (then `ff`, `fg`, `th`, `p`, `e`) |
| Global | `Ctrl+p` | Command Palette |
| Global | `Ctrl+Shift+R` | Recent Workspaces switcher |
| Global | `Ctrl+L` | Luna Dock (open / close) |
| Global | `Ctrl+H` | Session History (open Luna dock + history drawer) |
| Global | `Ctrl+K` | Inline Quick-Edit (Ctrl+K bar) |
| Global | `Ctrl+K T` | Theme picker |
| Global | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` | Font zoom in / out / reset |
| Global | `Ctrl+W` | Close active tab (guarded if unsaved changes) |
| Global | `Alt+1`–`9` | Switch buffer tab 1–9 |
| Global | `Ctrl+q` | Quit (guarded if unsaved changes) |
| Global | `F11` | Toggle Zen Mode (hide all chrome, center canvas) |
| Editor | `Ctrl+\` | Toggle vertical split |
| Editor | `Ctrl+G` / `Alt+G` | Go-to-Line (clean empty modal) |
| Editor | `Ctrl+Shift+O` | Go to Symbol in File (bottom Command Sheet) |
| Editor | `Ctrl+Shift+B` | Git branch switcher |
| Editor | `Alt+O` | Toggle Outline sidebar panel |
| Editor | `Alt+R` | Cycle column ruler (None → 80 → 100 → 120 → None) |
| Editor | `Ctrl+`` | Toggle Command Runner drawer |
| Editor | `Ctrl+Shift+M` | Toggle Problems panel (bottom drawer) |
| Editor | `Ctrl+Shift+H` | Search & Replace in Workspace |
| Editor | `Ctrl+O` / `Ctrl+I` | Jump List back / forward |
| Editor | `Ctrl+/` / `gcc` | Toggle line comment (Smart Pairs aware) |
| Editor | `Alt+Up` / `Alt+Down` | Move current line or selection up / down |
| Editor | `Shift+Alt+Down` | Duplicate current line or range down |
| Editor | `:sort` | Sort selected lines lexicographically |
| Editor | `<Space>` | Leader / which-key pending-chord popup (`ff`, `fg`, `th`, `p`, `e`, …) |
| Editor | `<Space> ff` | Fuzzy file picker |
| Editor | `<Space> fg` | Live grep |
| Editor | `<Space> th` | Theme picker |
| Editor | `gd` | Go to definition (LSP) |
| Editor | `K` | Hover (LSP) |
| Editor | `]d` / `[d` | Next / previous diagnostic |
| Editor | `grn` | Rename symbol (LSP) |
| Editor | `gb` | Git blame current line |
| Editor | `gp` | Git preview hunk at cursor |
| Editor | `]c` / `[c` | Next / previous git change |
| Editor | `za` / `zc` / `zo` | Toggle / close / open fold |
| Editor | `<Space> ff` | Fuzzy file picker |
| Editor | `<Space> fg` | Live grep |
| Editor | `<Space> th` | Theme picker |
| F1 | `F1` | Searchable keybindings reference sheet |
| Luna | `/fix` / `/review` / `/compact` / `/test` | Luna slash commands in the composer |
| Luna | `@file` | File mention in Luna chat (attaches bounded file context) |
| Luna Dock | `Ctrl+Enter` | Accept & write active `PendingDiff` |
| Luna Dock | `Esc` | Dismiss innermost layer (Inline Edit → History → Settings → Prompt Proxy → Dock) |
| Ex | `:` / live Ex suggestions | `:<cmd>` with prefix/substring scoring, Up/Down/Tab navigation |
| Ex | `:reloadconfig` / `:config reload` | Reload editor & Luna config live (no restart) |

---

## Configuration (`.meow/` & `~/.config/meow/`)

meow reads configuration from three layers (highest priority wins):

1. Runtime session changes (`:set`, `:theme`, `:theme <id>`)
2. Workspace config: `<workspace>/.meow/config.toml`
3. Global user config: `~/.config/meow/config.toml`
4. Built-in opinionated defaults

### Directory tree

```
~/.config/meow/
├── config.toml          # [editor], [font], [theme], [theme.overrides], [search]
└── themes/              # *.toml and *.json (VS Code) custom themes

<workspace>/.meow/       # created lazily, never auto-created on open
├── config.toml
├── tasks.toml
├── keymaps.toml
└── ignore
```

### Minimal `config.toml`

```toml
[editor]
wrap = true
minimap = true
tab_size = 4
expand_tab = true
line_numbers = true
relative_line_numbers = true

[font]
font_family = "JetBrainsMono Nerd Font"
font_size = 14.0
line_height = 1.5

[theme]
theme = "catppuccin-mocha"
dark_theme = "catppuccin-mocha"
light_theme = "github-light"

[theme.overrides]
# accent = "#89b4fa"
# cursor = "#cba6f7"
# selection = "#45475a"

[search]
exclude = [".git", "target", "node_modules"]
```

The `.meow/` directory is created only on explicit user action (`:meow init` / `:config local` / `Ctrl+P → "Config: Init Workspace"`). Opening a workspace never auto-creates it. Personal session state (MRU files, last workspace) lives in XDG state at `~/.local/state/meow/state.toml`, never inside the repo.

---

## Project Documentation & Community

- [CONTRIBUTING.md](CONTRIBUTING.md) — Architecture & UML diagrams, contributor standards, and the verification workflow.
- [DESIGN.md](DESIGN.md) — Design system, color tokens, spacing grid, and component specs.
- [AGENTS.md](AGENTS.md) — Agent conventions: crate boundaries, file-size rules, verification commands.
- [LICENSE](LICENSE) — MIT License.

Released under the [MIT License](LICENSE).
