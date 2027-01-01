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
    <a><img src="https://img.shields.io/badge/6--crate%20v0.2.0-purple?style=for-the-badge" alt="Architecture"/></a>
    <a><img src="https://img.shields.io/badge/License-MIT-green?style=for-the-badge" alt="MIT License"/></a>
  </p>
  <p align="center">
    <a href="#overview">Overview</a> ·
    <a href="#live-demo">Live Demo</a> ·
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

Designed as a daily-driver editor for developers who want a distraction-free, keyboard-first experience: a sharp 0px floating 3-panel shell (activity rail, file explorer, source control, split editor panes), unified `FocusStack` layer routing, non-blocking bottom-right toast stack, smart Nerd Font + UI sans pairing, soft line wrap, minimap, async multicore live grep, fuzzy finder, and 13 curated themes (including the corporate Meow Corporate Dark/Light pair) plus VS Code `.json` theme import. Configuration lives in a lazy `.meow/` workspace directory plus a global XDG config — zero repository pollution.

The editor ships with `meow-lsp`, a pure-Rust 12-language LSP client, and `meow-luna`, a BYOK AI agent powered by NVIDIA NIM (Nemotron 3.5 Super VL), OpenAI-compatible endpoints, Anthropic, Gemini, and key-less Ollama — featuring a 50–50 dock split, OpenCode-style inline tool summaries, `@file` mention autocomplete, Skills Marketplace, context pills, async local Hybrid RAG, and atomic `PendingDiff` approval with one-command undo.

---

## Live Demo

<p align="center">
  <img src="docs/media/features/v020_01_corporate_workbench.gif" width="800" alt="meow v0.2.0 corporate workbench preview" />
</p>

<p align="center">
  <b>Watch the full 1080p silent v0.2.0 demo:</b>
  <a href="docs/media/features/v020_05_full_tour_highlight.mp4"><code>docs/media/features/v020_05_full_tour_highlight.mp4</code></a> (40s · 1920×1080 · 30fps · H.264 · silent)
</p>

<p align="center">
  <i>All demos are silent, edge-to-edge 1080p H.264 recordings captured headlessly against the v0.2.0 corporate UI. Each feature clip ships with an optimized animated GIF preview (960px, ≤ 4 MB) for inline README/social rendering.</i>
</p>

### Full-Power Feature Recordings

| Preview | Focus & 1080p MP4 |
|---------|-------------------|
| <img src="docs/media/features/v020_01_corporate_workbench.gif" width="440" alt="v0.2.0 Corporate Workbench"/> | **v0.2.0 Corporate Workbench**<br/>Home Screen → Meow Corporate Dark ↔ Light theme switch → Explorer live filter + breadcrumbs → Sticky Scroll + draggable split panes + tab context menu.<br/>[Download 1080p MP4](docs/media/features/v020_01_corporate_workbench.mp4) (12s · silent) |
| <img src="docs/media/features/v020_02_search_multicursor_symbols.gif" width="440" alt="v0.2.0 Search, Multicursor & Symbols"/> | **Search, Multicursor & Symbols**<br/>`Ctrl+Shift+H` Project Search & Replace → `Ctrl+D` Multi-Cursor → `Ctrl+T` Workspace Symbol Search (`#`) → Jump History (`Alt+Left`/`Alt+Right`).<br/>[Download 1080p MP4](docs/media/features/v020_02_search_multicursor_symbols.mp4) (12s · silent) |
| <img src="docs/media/features/v020_03_git_diff_and_runner.gif" width="440" alt="v0.2.0 Git Diff & Runner"/> | **Git Diff & Command Runner**<br/>Source Control `Changes | History` commit inspector → `Unified | Split` word-level diff toggle → Inline Git Blame → Auto-detected Tasks + ANSI Command Runner clickable `file:line:col` jump.<br/>[Download 1080p MP4](docs/media/features/v020_03_git_diff_and_runner.mp4) (12s · silent) |
| <img src="docs/media/features/v020_04_enterprise_byok_ai.gif" width="440" alt="v0.2.0 Enterprise BYOK AI"/> | **Enterprise BYOK AI**<br/>Settings `AI & BYOK` Control Center (Local-Only toggle, masked key) → Luna dock `@file` picker + Context Chips → `Ctrl+K` inline slash prompts (`/review`, `/security`) → `New Chat` / `History` / `Export MD`.<br/>[Download 1080p MP4](docs/media/features/v020_04_enterprise_byok_ai.mp4) (12s · silent) |
| <img src="docs/media/features/v020_05_full_tour_highlight.gif" width="440" alt="v0.2.0 Full Tour Highlight"/> | **Full Tour Highlight Reel**<br/>Crisp fast-paced concatenated highlight of the cleanest moments from the feature clips above (01–04 and 06) — zero dead air, zero abrupt cutoffs. Ready for README hero, docs, and social sharing.<br/>[Download 1080p MP4](docs/media/features/v020_05_full_tour_highlight.mp4) (40s · silent) |
| <img src="docs/media/features/v020_06_responsive_and_pro_tools.gif" width="440" alt="v0.2.0 Responsive & Pro Tools"/> | **Responsive Layouts & Pro Tools (Waves 17–20)**<br/>Multi-Tab Command Runner + opt-in Performance HUD (FPS / ms / buffers / LSP) → `Ctrl+R` Recent Projects fuzzy sheet + bottom-drawer `TODOs` tab → `Ctrl+Alt+N` Scratchpad with pretty-printed JSON → `Help: System Health & Diagnostics` sanitized modal.<br/>[Download 1080p MP4](docs/media/features/v020_06_responsive_and_pro_tools.mp4) (14s · silent) |
| <img src="docs/media/features/01_smart_coding_and_multilang_lsp.gif" width="440" alt="Smart coding and multi-language LSP"/> | **Smart Coding & Multi-Language LSP**<br/>Smart indentation (`Enter` inside `{}` and Python `:`), auto-pairs, LSP completion, hover, diagnostics, and multi-language tabs (Rust, Python, TypeScript, Go, C).<br/>[Download 1080p MP4](docs/media/features/01_smart_coding_and_multilang_lsp.mp4) |
| <img src="docs/media/features/02_luna_ai_live_nvidia.gif" width="440" alt="Luna AI live NVIDIA NIM"/> | **Luna AI — Live NVIDIA NIM**<br/>Live NVIDIA NIM (`nemotron-3.5-super-vl-120b-a12b`) turn with `@focus` picker, `+ Thought...`, streamed Markdown table, Rust code fence, and Skills filter.<br/>[Download 1080p MP4](docs/media/features/02_luna_ai_live_nvidia.mp4) |
| <img src="docs/media/features/03_power_workflow_git_grep_split_themes.gif" width="440" alt="Power workflow: Git, Grep, Split, Themes"/> | **Power Workflow (Git, Grep, Split, Themes)**<br/>Fuzzy Finder, dark-on-mint Live Grep, Split Editor, single-sidebar Source Control with readable basenames, Command Runner, Markdown Preview, and Dark↔Light theme cycling.<br/>[Download 1080p MP4](docs/media/features/03_power_workflow_git_grep_split_themes.mp4) |

### Individual Feature Clips

| Preview | Focus & 1080p MP4 |
|---------|-------------------|
| <img src="docs/media/features/01_vim_editing_and_motions.gif" width="440" alt="Vim editing and motions"/> | **Vim Editing & Motions**<br/>Modal Vim motions, Insert mode beam caret, visual select/yank/paste, delete/undo/redo, live `/` search, and `:line` jump.<br/>[Download 1080p MP4](docs/media/features/01_vim_editing_and_motions.mp4) |
| <img src="docs/media/features/02_navigation_and_search.gif" width="440" alt="Navigation and search"/> | **Navigation & Search**<br/>Fuzzy Finder, Live Grep preview, File Symbols, Workspace Symbols, Go to Line, and Keybindings sheet.<br/>[Download 1080p MP4](docs/media/features/02_navigation_and_search.mp4) |
| <img src="docs/media/features/03_git_and_command_runner.gif" width="440" alt="Git and Command Runner"/> | **Source Control & Command Runner**<br/>Source Control commit input + changed files and integrated Command Runner / Problems / TODOs drawer.<br/>[Download 1080p MP4](docs/media/features/03_git_and_command_runner.mp4) |
| <img src="docs/media/features/04_lsp_and_diagnostics.gif" width="440" alt="LSP and diagnostics"/> | **LSP & Diagnostics**<br/>Diagnostics squiggles, Hover card, `F2` / `grn` Rename prompt, and Problems drawer with **Fix with Luna**.<br/>[Download 1080p MP4](docs/media/features/04_lsp_and_diagnostics.mp4) |
| <img src="docs/media/features/05_luna_ai_full_workflow.gif" width="440" alt="Luna AI full workflow"/> | **Luna AI Full Workflow**<br/>End-to-end Luna AI dock: `@file` mentions, tool trace expansion, Markdown response, `PendingDiff` card, Skills, and Settings.<br/>[Download 1080p MP4](docs/media/features/05_luna_ai_full_workflow.mp4) |
| <img src="docs/media/features/06_previews_splits_and_themes.gif" width="440" alt="Previews, splits, and themes"/> | **Previews, Splits & Themes**<br/>Split Editor focus switching, full-viewport Markdown Preview scrolling, Image Preview, and multi-theme switching.<br/>[Download 1080p MP4](docs/media/features/06_previews_splits_and_themes.mp4) |

---

## Screenshots

<p align="center">
  <img src="docs/screenshots/editor_dark.png" width="760" alt="Editor — Meow Midnight" />
</p>

### Core Editor, Themes & Previews

<table>
  <tr>
    <td><b>Home Screen</b></td>
    <td><b>Home Explorer</b></td>
    <td><b>Editor — GitHub Light</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/home.png" width="240" alt="Home Screen"/></td>
    <td><img src="docs/screenshots/home_explorer.png" width="240" alt="Home Explorer"/></td>
    <td><img src="docs/screenshots/editor_light.png" width="240" alt="Editor — GitHub Light"/></td>
  </tr>
  <tr>
    <td><b>Visual Selection</b></td>
    <td><b>Theme Picker</b></td>
    <td><b>Light Command Palette</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/04_editor_visual.png" width="240" alt="Visual Selection"/></td>
    <td><img src="docs/screenshots/theme_picker.png" width="240" alt="Theme Picker"/></td>
    <td><img src="docs/screenshots/21_light_command_palette.png" width="240" alt="Light Command Palette"/></td>
  </tr>
  <tr>
    <td><b>Markdown Preview</b></td>
    <td><b>Image Preview</b></td>
    <td><b>Binary Preview</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/markdown_preview.png" width="240" alt="Markdown Preview"/></td>
    <td><img src="docs/screenshots/image_preview.png" width="240" alt="Image Preview"/></td>
    <td><img src="docs/screenshots/binary_preview.png" width="240" alt="Binary Preview"/></td>
  </tr>
</table>

### Navigation, Search, Git & Tooling

<table>
  <tr>
    <td><b>Fuzzy File Finder</b></td>
    <td><b>Live Grep</b></td>
    <td><b>Command Palette</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/05_fuzzy_finder.png" width="240" alt="Fuzzy File Finder"/></td>
    <td><img src="docs/screenshots/live_grep.png" width="240" alt="Live Grep"/></td>
    <td><img src="docs/screenshots/command_palette.png" width="240" alt="Command Palette"/></td>
  </tr>
  <tr>
    <td><b>Find & Replace</b></td>
    <td><b>File Symbols</b></td>
    <td><b>Workspace Symbols</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/29_find_replace.png" width="240" alt="Find & Replace"/></td>
    <td><img src="docs/screenshots/32_symbols_sheet.png" width="240" alt="File Symbols"/></td>
    <td><img src="docs/screenshots/36_ws_symbols.png" width="240" alt="Workspace Symbols"/></td>
  </tr>
  <tr>
    <td><b>Split Editor</b></td>
    <td><b>Source Control</b></td>
    <td><b>Command Runner</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/30_split_editor.png" width="240" alt="Split Editor"/></td>
    <td><img src="docs/screenshots/33_git_panel.png" width="240" alt="Source Control"/></td>
    <td><img src="docs/screenshots/34_command_runner.png" width="240" alt="Command Runner"/></td>
  </tr>
  <tr>
    <td><b>Problems Drawer</b></td>
    <td><b>Keybindings Sheet</b></td>
    <td><b>Neovim Tutor</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/31_problems_drawer.png" width="240" alt="Problems Drawer"/></td>
    <td><img src="docs/screenshots/35_keybindings_sheet.png" width="240" alt="Keybindings Sheet"/></td>
    <td><img src="docs/screenshots/07_tutor.png" width="240" alt="Neovim Tutor"/></td>
  </tr>
</table>

### LSP Intelligence & Dialogs

<table>
  <tr>
    <td><b>LSP Diagnostics</b></td>
    <td><b>LSP Completion</b></td>
    <td><b>LSP Hover</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/15_lsp_diagnostics.png" width="240" alt="LSP Diagnostics"/></td>
    <td><img src="docs/screenshots/16_lsp_completion.png" width="240" alt="LSP Completion"/></td>
    <td><img src="docs/screenshots/17_lsp_hover.png" width="240" alt="LSP Hover"/></td>
  </tr>
  <tr>
    <td><b>LSP Rename</b></td>
    <td><b>Unsaved Changes Dialog</b></td>
    <td><b>Save As Dialog</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/18_lsp_rename.png" width="240" alt="LSP Rename"/></td>
    <td><img src="docs/screenshots/19_unsaved_dialog.png" width="240" alt="Unsaved Changes Dialog"/></td>
    <td><img src="docs/screenshots/20_save_as_dialog.png" width="240" alt="Save As Dialog"/></td>
  </tr>
</table>

### Luna AI Agent (BYOK)

<table>
  <tr>
    <td><b>Luna Dock</b></td>
    <td><b>Luna Tool Traces</b></td>
    <td><b>Luna @File Picker</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/luna_dock.png" width="240" alt="Luna Dock"/></td>
    <td><img src="docs/screenshots/37_luna_chat_trace.png" width="240" alt="Luna Tool Traces"/></td>
    <td><img src="docs/screenshots/38_luna_mention.png" width="240" alt="Luna File Mention"/></td>
  </tr>
  <tr>
    <td><b>Luna Diff Review</b></td>
    <td><b>Luna Question Gate</b></td>
    <td><b>Luna Plan DAG</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/28_luna_diff.png" width="240" alt="Luna Diff Review"/></td>
    <td><img src="docs/screenshots/22_luna_gate.png" width="240" alt="Luna Question Gate"/></td>
    <td><img src="docs/screenshots/23_luna_plan.png" width="240" alt="Luna Plan DAG"/></td>
  </tr>
  <tr>
    <td><b>Luna Multi-Agent</b></td>
    <td><b>Luna Skills Marketplace</b></td>
    <td><b>Luna Human Voice</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/24_luna_agents.png" width="240" alt="Luna Multi-Agent"/></td>
    <td><img src="docs/screenshots/39_luna_skills.png" width="240" alt="Luna Skills Marketplace"/></td>
    <td><img src="docs/screenshots/25_luna_human.png" width="240" alt="Luna Human Voice"/></td>
  </tr>
  <tr>
    <td><b>Luna Media Capture</b></td>
    <td><b>Luna Light Theme</b></td>
    <td><b>Brand Mark</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/26_luna_media.png" width="240" alt="Luna Media Capture"/></td>
    <td><img src="docs/screenshots/27_luna_light.png" width="240" alt="Luna Light Theme"/></td>
    <td align="center"><img src="docs/screenshots/logo.svg" width="96" alt="meow logo"/></td>
  </tr>
</table>

### v0.2.0 Feature Showcase (Corporate UI)

New in `v0.2.0`: the sharp `meow-corporate-dark` / `meow-corporate-light` theme pair (`0px` corners, `1px` dividers) plus the flagship features below.

<table>
  <tr>
    <td><b>Sticky Scroll</b></td>
    <td><b>Tab Splits & Context Menu</b></td>
    <td><b>Project Search & Replace</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/40_corporate_dark_sticky_scroll.png" width="240" alt="Sticky Scroll"/></td>
    <td><img src="docs/screenshots/41_tab_context_menu_splits.png" width="240" alt="Tab Splits"/></td>
    <td><img src="docs/screenshots/42_project_search_replace.png" width="240" alt="Search & Replace"/></td>
  </tr>
  <tr>
    <td><b>Multi-Cursor & Folding</b></td>
    <td><b>Word-Level Split Diff</b></td>
    <td><b>Git History & Inline Blame</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/43_multi_cursor_folding_minimap.png" width="240" alt="Multi-Cursor"/></td>
    <td><img src="docs/screenshots/44_word_level_split_diff.png" width="240" alt="Split Diff"/></td>
    <td><img src="docs/screenshots/45_git_history_inline_blame.png" width="240" alt="Git Blame"/></td>
  </tr>
  <tr>
    <td><b>Command Runner & Tasks</b></td>
    <td><b>AI & BYOK Control Center</b></td>
    <td><b>Ctrl+K Slash Prompts</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/46_runner_tasks_ansi_links.png" width="240" alt="Command Runner"/></td>
    <td><img src="docs/screenshots/47_settings_byok_enterprise.png" width="240" alt="BYOK"/></td>
    <td><img src="docs/screenshots/48_inline_ctrl_k_slash_prompts.png" width="240" alt="Ctrl+K"/></td>
  </tr>
  <tr>
    <td><b>Luna @File Mention</b></td>
    <td><b>Outline & Workspace Symbols</b></td>
    <td><b>Zen Mode</b></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/49_luna_context_shield_mention.png" width="240" alt="Luna Mention"/></td>
    <td><img src="docs/screenshots/50_outline_and_ws_symbols.png" width="240" alt="Outline"/></td>
    <td><img src="docs/screenshots/51_zen_mode.png" width="240" alt="Zen Mode"/></td>
  </tr>
</table>

Screenshots are auto-regenerated silently via isolated Hyprland headless capture (`python3 scripts/visual_qa.py --sync-docs`), and live-motion 1080p silent demos are rendered via `python3 scripts/record_v12_suite.py` / `python3 scripts/record_demo_headless.py` / `python3 scripts/record_v020_media.py`.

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
| **13-Theme Engine** | Catppuccin Mocha, One Dark Pro, Dracula, Tokyo Night Storm, GitHub Dark, Nord, Gruvbox Dark, Rosé Pine Moon, GitHub Light, Solarized Light, Meow Midnight, Meow Corporate Dark (default), Meow Corporate Light. Plus VS Code `.json` theme import and per-channel overrides. |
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
| **Explorer live inline create/rename/delete** | `a`/`A` (new file/folder) and `r` (rename) open a live-validated inline row validated against `explorer_validate` (`theme.error` border + reason; `Enter` blocked until valid); `d` opens a crisp FocusStack confirmation modal before any destructive delete. New files open in the active pane. |
| **Problems drawer filters** | Severity toggles (`All`/`Errors`/`Warnings`/`Info`) with live counts plus a compact text substring filter (path, message, code); pure, unit-tested filter/grouping logic. Click-to-jump and the compact empty state preserved. |
| **Source Control discard & unified diff** | `↺` on an unstaged change opens a FocusStack confirmation before `git restore`; clicking any modified file opens a read-only unified diff with line numbers, hunk headers, and `theme.diff_*` tints. |
| **LSP completion & hover popups** | Completion popup with crisp kind badges (`fn`/`struct`/`var`/`kw`/`mod`/`type`), UTF-8-safe matched-prefix highlight, right-aligned detail, and viewport clamp. Hover card with signature header, `1px` divider, scrollable body, clamped inside viewport bounds. |
| **Line manipulation ops** | `Alt+Up`/`Alt+Down` move the current line or selection; `Shift+Alt+Down` duplicates; `:sort` sorts the selected range — all as single undoable transactions in pure `meow-core`. |
| **Automatic secret redaction** | Luna redacts leaked API keys/tokens (`nvapi-`, `sk-ant-`, `sk-`, `AIza`, `ghp_`, `AKIA`, `xoxb-`, `xoxp-`), `Authorization: Bearer <token>`, PEM private key blocks, `.env`-style assignments (`API_KEY=`, etc.), and JWTs (`eyJ...`) to `[REDACTED_SECRET]` in all LLM-bound tool outputs, context pills, session exports, and persisted sessions. |
| **Crash-safe Session Restore** | Workspace sessions stored under XDG state (`$XDG_STATE_HOME/meow/sessions/<workspace_hash>.json`, never inside the project) via atomic temp-sibling write + rename. Restores ordered tabs, active tab, per-buffer cursor/scroll clamped to buffer bounds, split ratio, sidebar width/open state, and bottom drawer height/open state; missing files skipped gracefully. Auto-saved on exit and tab/layout changes. |
| **Project Search & Replace** | `Ctrl+Shift+F`/`Ctrl+Shift+H` with match case, whole word, regex (invalid regex → structured error, zero panics), include/exclude globs, `.gitignore` awareness, binary skipping, dry-run planner reporting `N replacements across M files`, atomic per-file writes, `Replace in File`/`Replace All` behind a `0px`-corner confirmation modal, and open-buffer sync after replacement. |
| **Document Outline** | Pure-Rust fallback symbol extractor (Rust `fn`/`struct`/`enum`/`trait`/`impl`/`mod`, JS/TS `function`/`class`/`interface`/`type`, Python `def`/`class`, C/C++, Go, Markdown headings) with `enclosing_symbol` resolution; Outline sidebar panel with kind badges, filter input, active-symbol highlight, single-click jump, and the enclosing symbol appended to the breadcrumbs bar. |
| **Code Folding & Word Wrap** | Foldable brace/indentation ranges with `FoldState` (`toggle_fold`/`fold_all`/`unfold_all`, zero panics), Vim `za`/`zM`/`zR` keys, Command Palette fold entries, gutter chevrons, and `View: Toggle Word Wrap` (`Alt+Z`). |
| **Sticky Scroll** | Enclosing parent scope headers (`impl EditorView {` → `pub fn render(...) {`) pinned at the top of the canvas as you scroll deep (up to 3, indentation/brace hierarchy, zero panics). `View: Toggle Sticky Scroll` palette command + Settings toggle; `editor.sticky_scroll` (default `on`). |
| **Word-Level Intra-Line Diff** | Changed tokens inside modified lines get a crisp semantic tint instead of flat line highlighting; UTF-8 char-boundary-safe, bounded LCS character diff for Git diff and Luna `PendingDiff` review. |
| **`Unified | Split` Diff Mode** | Side-by-side `old | new` columns with a crisp `1px` divider, synchronized scroll, aligned line numbers, and paired `-`/`+` line alignment via the pure split-row aligner. `View: Toggle Split Diff` palette command. |
| **Per-Hunk AI Review** | `Accept Hunk` / `Reject Hunk` on individual `PendingDiff` hunks (in addition to `Accept All` / `Reject All`), with atomic undo history via the pure per-hunk applicator. |
| **Project Task Runner** | Auto-discovered tasks from `Cargo.toml`, `package.json` scripts, `Makefile` targets, and `pyproject.toml` (`pytest`); `Tasks: Run Task` palette command + Command Runner Tasks dropdown. ANSI SGR color/bold output mapped to `theme.*` tokens with clickable `file:line[:col]` links preserved. Up/Down command history in the runner input. |
| **Opt-In AI Inline Completions (FIM)** | Fill-in-the-Middle ghost text behind an opt-in `AI & BYOK` Settings toggle (default `off`), `editor.fim_enabled` + `editor.fim_debounce_ms`; gated by `policy.toml`, ContextShield (`.env*`/`*.pem`/`*.key`/`*secret*`), and secret redaction before any AI call. |
| **Inline Git Blame** | `git blame --line-porcelain` whole-file blame cached per `(file, buffer revision)` in a bounded LRU cache, rendered as a muted annotation at the end of the cursor line; `Git: Toggle Inline Blame` / `Settings: Toggle Inline Git Blame` palette commands. |
| **Cross-file Jump History** | `Ctrl+O`/`Ctrl+I` jump list plus `Alt+Left`/`Alt+Right` navigation across files, with location push on jumps. |
| **Gutter Bookmarks** | Toggle / next / previous / clear per-file bookmarks (wrapping), persisted on the workspace; `View: Next Bookmark` / `View: Previous Bookmark` / `View: Clear Bookmarks` palette commands. |
| **LSP Actions** | `F2` rename symbol, `Ctrl+.` quick fix at the cursor, `Shift+Alt+F` format document, plus `format_on_save` running LSP formatting after atomic save. |
| **Pre-AI Workspace Checkpoints** | Bounded ring (last 10) of atomic file-content snapshots taken before AI `PendingDiff` multi-file edits, restorable atomically. |
| **`@file` Mention Picker** | Workspace-relative file autocomplete in the Luna composer with deduplicated context pills; `ContextShield` blocks sensitive files from AI context. |
| **Git History Inspector & Commit Diff** | Source Control `Changes | History` tabs: full `git log` parsed into structured commits (short/full hash, author, date, subject, refs) with changed-files listing and per-commit unified diff, opened in the existing `Unified | Split` word-level diff viewer. |
| **Workspace Symbol Search (`Ctrl+T` / `#`)** | Jump to any symbol across the workspace: `.gitignore`-aware parallel scan with fuzzy prefix-boosted ranking and kind badges (`fn`, `struct`, `enum`, `trait`, `class`, `mod`); `Ctrl+T` and `#` in the Command Palette open the symbol sheet, `Alt+Left` returns via Jump History. |
| **Tab-Stop Snippets** | `Edit: Insert Snippet` palette command with `$1`, `${1:placeholder}`, `$0` tab stops parsed into ordered stop ranges (UTF-8 safe); built-in snippets for Rust, TS/JS, Python, Go; Insert-mode `Tab`/`Shift+Tab` steps through stops, `Esc` exits cleanly. |
| **Diff: Clipboard / Saved on Disk** | Palette commands `Diff: Compare Active File with Clipboard` and `Diff: Compare Active File with Saved on Disk` open a read-only unified diff in the diff viewer. |
| **Luna Multi-Session History** | Sessions persist atomically (`0600`) under `~/.local/state/meow/luna_sessions/` (never `.meow/`), secrets redacted before persisting; dock header gains `New Chat (+)`, `History` (switch/delete), and `Export MD` (copy Markdown transcript to clipboard + toast). |
| **Custom user keybindings** (`~/.config/meow/keymap.toml`) | Pure override loader & conflict detector (`key`, `action`, `context` ∈ {global, normal, insert, visual}); malformed TOML shows a toast warning and falls back to defaults safely. `detect_conflicts()` flags duplicate `(context, key)` pairs. The `F1` keybindings sheet highlights overridden bindings with a `Custom` badge and conflicts with a `theme.warning` badge. Palette: `Keymap: Open keymap.toml` (creates a starter file atomically if missing) and `Keymap: Reload Keymap` (live reload + toast).
| **Multi-Tab Command Runner** | Up to 8 concurrent runner tabs, each with its own ANSI-parsed output, clickable `file:line[:col]` links, exit status, elapsed time, and independent Up/Down history. `0px`-corner tab strip in the drawer header with `+ New Tab` (capped at 8), active-tab underline/accent, per-tab status dot (`Running` / `Exit 0` / `Exit N`), and `×` close (always keeping at least 1 tab).
| **External file-change auto-reload & conflict banner** | Pure per-buffer `(mtime, byte_len)` change detector checked on focus/poll. Clean buffers auto-reload from disk with cursor/scroll clamped and a `Reloaded external change` toast. Dirty buffers never get overwritten — a `theme.warning` banner (`File changed on disk`) offers `[Reload from Disk]`, `[Compare Diff]` (unified diff vs. disk), and `[Keep Local]`.
| **Large-File 120 FPS guard** | Pure classifier flags `LargeFileMode` when `byte_len > 2 MB`, `line_count > 50k`, or any sampled line exceeds 10k chars (minified bundles). Heavy per-frame extras (word-occurrence scans, minimap density, sticky scroll, FIM) are bypassed; rope scrolling/editing/basic search stay snappy. `LARGE` badge in the status bar.
| **Opt-In Performance HUD** | `View: Toggle Performance HUD` (default off) renders a crisp floating top-right telemetry strip — rolling FPS, frame time (ms), open buffer count, active LSP count — using `theme.*` tokens. |
| **Smart Auto-Close & Auto-Indent** | Insert-mode auto-close pairs `()[]{}""''`` with skip-over, pair-backspace on empty pairs, surround selection, and `don't` apostrophe skip (`editor.autopairs`, default `on`); smart `Enter` expands `{|}` into an indented 3-line block. Insert-mode only — Vim Normal mode and the `nvim` oracle are untouched. |
| **Case & JSON Transforms** | Command Palette: `Edit: Transform to lowercase` (plus snake/camel/upper/kebab), `Edit: Pretty-Print JSON`, and `Edit: Minify JSON` with a line/column toast on invalid JSON (buffer left unmodified). |
| **Scratch Buffers** | `Ctrl+Alt+N` + palette + Home Screen opens untitled `Scratch-N` buffers (`is_scratch`) with no "Save changes?" nag unless explicitly saved; muted `SCRATCH` status-bar pill. |
| **System & Workspace Health** | Command Palette "Help: System Health & Diagnostics" opens a 0px-corner, clamped, scrollable modal (app/build, config/security, LSP, AI/governance) with one-click `Copy Sanitized Report` — guaranteed zero API keys, secrets, prompts, or file contents. |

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

### BYOK Control Center & Enterprise Security

| Capability | Entry |
|------------|-------|
| **BYOK Settings** | Settings → **AI & BYOK**, or the Luna dock header gear → "Configure BYOK Provider". |
| **Provider selector** | NVIDIA NIM, OpenAI, Anthropic, Google Gemini, Ollama (Local), Custom OpenAI-Compatible (Azure, LiteLLM, vLLM, Bedrock gateways, corporate proxies). |
| **Editable endpoint + model** | Base URL pre-filled per provider, editable for enterprise gateways; Model ID selector/input with per-provider defaults. |
| **Secure API key entry** | Masked input (`••••••••a1b2`) with Show/Hide toggle and Clear; never logged or shown raw. |
| **Env-var fallback** | `NVIDIA_API_KEY` / `OPENAI_API_KEY` / `ANTHROPIC_API_KEY` / `GEMINI_API_KEY` — shows a `Using env: …` badge so keys never need to be saved to disk. |
| **Secure key storage** | Persisted only to user-private XDG config (`~/.config/meow/luna.toml`) via atomic temp-sibling write + rename with `0600` permissions — never in `.meow/`. |
| **Local-Only Mode** | Toggle enforcing that only loopback hosts (`localhost`, `127.0.0.1`, `::1`) are reachable — remote outbound requests are blocked with a clear message before any network call. |
| **Test Connection** | Non-blocking button reporting `Connected · <latency>` or a concise actionable error, never leaking keys. |
| **Quick Model Switcher** | Click the provider/model badge in the Luna dock footer to cycle among configured BYOK profiles (NVIDIA NIM, OpenAI, Anthropic, Gemini, Ollama, Custom); selection is persisted to `~/.config/meow/luna.toml`. |

### Smart AI Workflows

| Capability | Entry |
|------------|-------|
| **AI: Explain Selection** | Concise explanation of selected code / current symbol in the AI panel. |
| **AI: Refactor Selection** | Clean improvements proposed as a `PendingDiff` (Accept / Reject / Undo). |
| **AI: Fix Diagnostics at Cursor** | Packages the active file snippet + exact LSP error/warning into a targeted fix `PendingDiff`. |
| **AI: Generate Unit Tests** | Idiomatic unit tests for the selected function/module. |
| **Draft Commit** | Source Control "Draft with Luna" reads the staged `git diff` and builds a conventional-commit prompt (`<type>: <subject>`, `<= 72` char subject). |
| **Context chips** | Above the composer: `File:`, `Selection: Lx–y`, `Diagnostics:`, `Symbol:` chips with `×` to remove before sending. |
| **Telemetry footer** | Provider/model badge, `LOCAL ONLY` lock badge, last-request latency, session token count, plus a `N secrets redacted` warning badge when DLP redacts a turn. |
| **Inline `Ctrl+K` AI Edit** | `Ctrl+K` opens a sharp floating edit bar anchored to the selection; pick a slash prompt or type an instruction, then review the resulting edit as an atomic `PendingDiff` (Accept / Reject / Undo). |
| **Slash Prompt Library** | `/review`, `/security`, `/refactor`, `/tests`, `/docs` built-ins plus team-custom `.meow/prompts/*.md`, available in the AI composer and the `Ctrl+K` bar. |

### Data Loss Prevention (DLP)

| Capability | Behavior |
|------------|----------|
| **Outbound secret redaction** | OpenAI `sk-...`, AWS `AKIA...`, GitHub `ghp_`/`github_pat_...`, Bearer tokens, JWTs, and PEM private keys are redacted to `[REDACTED_SECRET]` from outbound AI payloads before any provider call (enforced in `start_turn`). |
| **`.meowignore` Context Shield** | Sensitive files (`.env`, `.env.*`, `*.pem`, `*.key`, `id_rsa`, `id_ed25519`, `credentials.json`, `*secret*`, plus user `.meowignore` patterns) are blocked from AI context attachment with a "Blocked by AI Context Shield" notice. Nothing under `.meow/` is auto-created — only what already exists is read. |
| **Zero-content usage ledger** | One JSONL record per completed turn to `~/.local/state/meow/ai_usage.jsonl` (`0600`) with only `timestamp_utc`, `provider`, `model`, `local_only`, `prompt_tokens`, `completion_tokens`, `latency_ms`, `secrets_redacted` — never prompt text, file names, or keys. `AI: Copy Usage Summary` aggregates turns, tokens by provider/model, and secrets redacted. |

### Safety

Unapproved diffs are **never** written to disk. Every accepted edit snapshots the pre-edit file contents so `Luna: Undo Last Edit` restores them exactly. Native OpenAI-compatible function calling (`"tools"` + streamed `delta.tool_calls`) is used where the provider supports it, with prompt-injected JSON lines kept as a fallback.

### Enterprise `policy.toml` guardrail

An optional, read-only `~/.config/meow/policy.toml` (never auto-created) applies corporate guardrails on top of the user's BYOK settings: `force_local_only` (loopback-only networking), `allowed_providers` (provider allowlist), and `disable_ai` (cleanly disables outbound AI with a corporate notice). Permissive by default when the file is absent or malformed; a `POLICY` lock badge appears in the Luna dock header when a policy is active.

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
GitHub Releases `v0.2.0`) or build locally:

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
| Editor | `Ctrl+D` | Multi-cursor: add next occurrence of the current word/selection |
| Editor | `Ctrl+Shift+L` | Multi-cursor: select every occurrence of the current word/selection |
| Editor | `Alt+Click` | Multi-cursor: toggle a secondary cursor at the clicked position |
| Editor | `Esc` | Multi-cursor: collapse to the single primary cursor |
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
