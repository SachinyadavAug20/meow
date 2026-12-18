<div align="center">
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="docs/screenshots/meow-logo-light.svg" />
    <img src="docs/screenshots/meow-logo.svg" width="340" alt="meow" />
  </picture>
  <p align="center"><b>Code with intention.</b></p>
  <p align="center">
    <a><img src="https://img.shields.io/badge/Rust-1.87+-8A2BE2?style=for-the-badge&logo=rust" alt="Rust"/></a>
    <a><img src="https://img.shields.io/badge/GPUI-0.2-blue?style=for-the-badge" alt="GPUI"/></a>
    <a><img src="https://img.shields.io/badge/Neovim%20Oracle-63%2F63-brightgreen?style=for-the-badge" alt="Neovim Oracle"/></a>
    <a><img src="https://img.shields.io/badge/License-MIT-green?style=for-the-badge" alt="MIT License"/></a>
  </p>
  <p align="center">
    <a href="#overview">Overview</a> ·
    <a href="#screenshots">Screenshots</a> ·
    <a href="#features">Features</a> ·
    <a href="#quick-start">Quick Start</a> ·
    <a href="#keybindings">Keybindings</a> ·
    <a href="#configuration">Configuration</a> ·
    <a href="CONTRIBUTING.md">Contributing</a> ·
    <a href="LICENSE">License</a>
  </p>
</div>

---

## Overview

**meow** is a minimal, zero-bloat, native GUI text editor written in pure Rust using [GPUI](https://gpui.rs) for GPU-accelerated rendering. It delivers full Neovim-modal fidelity (verified against a `nvim --headless` oracle covering all 63 parity cases) with a 127 ms cold start, zero Electron, and a strict four-crate modular architecture.

Designed as a daily-driver editor for developers who want a distraction-free, keyboard-first experience: a floating 3-panel shell (activity rail, file explorer, main canvas), soft line wrap, minimap, async multicore live grep, fuzzy finder, and 10 curated themes including VS Code `.json` theme import. Configuration lives in a lazy `.meow/` workspace directory (like `.vscode/`) plus a global XDG config — zero repository pollution. An upcoming `meow-luna` AI plugin architecture will reuse the same design tokens and 4px/8px spacing grid.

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
</table>

Screenshots are auto-regenerated on every visual QA run via `python3 scripts/visual_qa.py --sync-docs`, so they always match the current build.

---

## Features

| Feature | Description |
|---------|-------------|
| **Native Vim modal engine** | Normal / Insert / Visual / Command / Explorer / FilePicker / LiveGrep modes, verified against `nvim --headless` oracle (63/63 parity cases). Transactional undo/redo grouped per change, `.` dot-repeat with count override, Neovim register semantics (`"0` yank-only, `"_` black-hole, `"a`-`"Z` append). |
| **Viewport scroll** | `zz`/`zt`/`zb`/`Ctrl-e`/`Ctrl-y`/`H`/`M`/`L` viewport commands with sticky `desired_col` (`curswant`) preserved across blank/short lines. |
| **Floating 3-panel UI** | Activity rail, collapsible file explorer, and main canvas with soft wrap, line numbers, relative line numbers, and minimap. |
| **Async multicore Live Grep** | Filesystem walk + scan runs off the UI thread on GPUI's background executor with Rayon parallelism; debounced, never blocks rendering. |
| **Fuzzy Finder** | Workspace-relative path matching so `ui/view` finds `crates/meow-ui/src/view.rs`; MRU file integration on the Home Screen. |
| **Official language icons** | Brand-accurate 24×24 SVG glyphs for 35+ languages and 20+ file types, rendered crisply at 14–16px in Explorer, Tab Bar, Breadcrumb, and Status Bar. |
| **11-Theme Engine** | Catppuccin Mocha, One Dark Pro, Dracula, Tokyo Night Storm, GitHub Dark, Nord, Gruvbox Dark, Rosé Pine Moon, GitHub Light, Solarized Light, Meow Midnight. Plus VS Code `.json` theme import and per-channel overrides. |
| **Nerd Font defaults** | Auto-detects JetBrainsMono Nerd Font (and alternates) with dynamic font size (`Ctrl+=/-/0`) and line height. |
| **Lazy `.meow/` ecosystem** | Workspace-scoped `config.toml`, `tasks.toml`, `keymaps.toml`, `ignore` created only on explicit user action; global config at `~/.config/meow/config.toml`. |
| **XDG session state** | MRU files and last workspace in `~/.local/state/meow/state.toml` — never inside the repo. |
| **Built-in Neovim Tutor** | Full interactive tutor (Lessons 0–7) accessible via `<Space>T` or `:tutor`. |

---

## Quick Start & Installation

### Install

```bash
cargo install --path crates/meow-app --locked
```

This builds the release binary and installs it to `~/.cargo/bin/meow`. Make sure
`~/.cargo/bin` is on your `$PATH`, then launch from anywhere:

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
cargo build --release -p meow-app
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
| Home Screen | `:` | Command bar |
| Home Screen | `0`–`9` | Open MRU file by index |
| Home Screen | `<Space>` | Leader (then `ff`, `fg`, `th`, `p`, `e`) |
| Global | `Ctrl+p` | Fuzzy file picker |
| Global | `Ctrl+f` | Toggle explorer sidebar (3-state) |
| Global | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` | Font zoom in / out / reset |
| Global | `Alt+1`–`9` | Switch buffer tab 1–9 |
| Global | `Ctrl+q` | Quit (guarded if unsaved changes) |
| Editor | `<Space> ff` | Fuzzy file picker |
| Editor | `<Space> fg` | Live grep |
| Editor | `<Space> th` | Theme picker |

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
- [LICENSE](LICENSE) — MIT License.

Released under the [MIT License](LICENSE).
