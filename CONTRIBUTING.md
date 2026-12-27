# Contributing to meow

Thank you for considering a contribution to **meow** — a minimal, GPU-accelerated modal code editor in pure Rust. This guide is for open-source Rust contributors and covers the architecture, the contributor standards, and the verification workflow every PR must pass.

## Table of Contents

- [Architecture & Crate Boundaries](#architecture--crate-boundaries)
- [Core Domain Model](#core-domain-model)
- [Keystroke & Input Dispatch](#keystroke--input-dispatch)
- [120 FPS Render & Cache Pipeline](#120-fps-render--cache-pipeline)
- [Theme & `.meow/` Config Resolution](#theme--meow-config-resolution)
- [Contributor Standards](#contributor-standards)
- [Verification Workflow](#verification-workflow)
- [Visual QA Harness](#visual-qa-harness)
- [Visual QA Gallery & Demo Recordings](#visual-qa-gallery--demo-recordings)
- [Adding a Test or Modal](#adding-a-test-or-modal)
- [Commit Convention](#commit-convention)
- [License](#license)

## Architecture & Crate Boundaries

meow follows a strict **six-crate** Clean Architecture. Every dependency points **inward only**.

```mermaid
flowchart TB
    subgraph deps["External dependencies"]
        gpui["gpui 0.2.2"]
        ropey["ropey"]
        rayon["rayon"]
        serde["serde / toml"]
    end

    subgraph app["meow-app (wiring only)"]
        app_main["main.rs"]
    end

    subgraph ui["meow-ui (GPUI rendering)"]
        view["EditorView / EditorCanvas"]
        theme["ThemeEngine"]
        sidebar["FileExplorer"]
        overlays["Overlays / modals"]
        keymap["Keymap"]
    end

    subgraph engine["meow-engine (vim engine + workspace)"]
        vim["VimEngine + modes"]
        ws["Workspace"]
        syntax["Highlighter adapter"]
    end

    subgraph core["meow-core (pure data model, ZERO gpui)"]
        buffer["Buffer + ropey::Rope + UndoStack"]
        mode["Mode / EditorCommand"]
        position["Position / cursor motion"]
        language["Language / highlighting"]
    end

    deps --> app
    gpui --> app
    gpui --> ui
    ropey --> core
    serde --> core
    app --> ui
    app --> engine
    app --> core
    ui --> engine
    ui --> core
    engine --> core

    style core fill:#1e1e2e,stroke:#45475a,color:#89b4fa
    style engine fill:#1e1e2e,stroke:#45475a,color:#89b4fa
    style ui fill:#1e1e2e,stroke:#45475a,color:#89b4fa
    style app fill:#1e1e2e,stroke:#45475a,color:#89b4fa
```

**Strict rule: zero `gpui`, `tokio`, `rmpv`, or `nvim` dependencies in `meow-core`, `meow-engine`, `meow-lsp`, or `meow-luna`.** `meow-core` imports only `ropey` and `thiserror`. `meow-engine` imports `meow-core` only. `meow-lsp` and `meow-luna` are standalone pure-Rust crates. `meow-ui` imports `meow-core` + `meow-engine` + `gpui` (routing all Luna types through `meow_engine::luna::*`). `meow-app` is `main.rs` wiring only — no editor logic.

## Core Domain Model

```mermaid
classDiagram
    class EditorView {
        +handle_key_down()
        +render_canvas()
        +toggle_explorer()
    }
    class EditorSession {
        +workspace: Workspace
        +theme: ThemeDef
        +state: StateStore
    }
    class Workspace {
        +root: Path
        +buffers: Map<Path, Buffer>
        +active_buffer: Buffer
    }
    class Buffer {
        +rope: ropey::Rope
        +undo: UndoStack
        +cursor: Position
        +dirty: bool
    }
    class UndoStack {
        +push()
        +undo()
        +redo()
    }
    class VimEngine {
        +mode: Mode
        +dispatch(keys)
    }
    class Mode {
        <<enumeration>>
        Normal
        Insert
        Visual
        Command
        Explorer
        FilePicker
        LiveGrep
    }
    class ThemeEngine {
        +theme_def: ThemeDef
        +apply(theme_id)
    }
    class ThemeDef {
        +background
        +foreground
        +accent
    }
    class FileExplorer {
        +render_tree()
        +open_file(path)
    }
    class LiveGrep {
        +search(query)
        +results: Vec<Match>
    }
    class StateStore {
        +recent_files: Vec<Path>
        +last_workspace: Path
        +persist()
    }

    EditorView "1" --> "1" EditorSession
    EditorSession "1" *-- "1" Workspace
    Workspace "1" *-- "*" Buffer
    Buffer "1" *-- "1" UndoStack
    Buffer "1" --> "1" Position
    VimEngine "1" --> "1" Mode
    EditorView --> VimEngine
    ThemeEngine "1" --> "1" ThemeDef
    EditorSession --> ThemeEngine
    Workspace --> FileExplorer
    Workspace --> LiveGrep
    EditorSession --> StateStore
```

`Buffer` owns a `ropey::Rope` (rope for efficient edits) and an `UndoStack`. `VimEngine` drives the current `Mode`. `ThemeEngine` applies a `ThemeDef` (10 built-ins + VS Code `.json` import + custom `.toml` themes). `StateStore` persists MRU files and last workspace to XDG state.

## Keystroke & Input Dispatch

```mermaid
sequenceDiagram
    participant OS as Wayland / GPUI
    participant EV as EditorView::handle_key_down
    participant GC as Global Chords<br/>(Ctrl+p, Ctrl+f, Zoom)
    participant AM as Active Modal<br/>(Finder / Grep / Theme / Palette)
    participant FE as FileExplorer
    participant HS as HomeScreen
    participant VE as VimEngine<br/>(Mode)
    participant EC as EditorCanvas<br/>(re-render)

    OS->>EV: on_key_down(key)
    EV->>GC: Ctrl+p / Ctrl+f / Ctrl+=/- /0?
    alt global chord matched
        GC-->>EV: handled, return
    else no global chord
        EV->>AM: active modal open?
        alt modal open
            AM->>AM: consume key
            AM-->>EV: update modal view
        else no modal
            EV->>FE: explorer focused?
            alt explorer focused
                FE->>FE: navigate / open
            else editor focused
                EV->>HS: home screen?
                alt home screen
                    HS->>HS: route key
                else buffer editing
                    EV->>VE: mode-aware dispatch
                    VE->>VE: Normal / Insert / Visual / Command
                end
            end
        end
    end
    EV->>EC: request re-render
    EC-->>OS: composite frame @120 FPS
```

The dispatcher walks a fixed **6-tier priority chain** on every keystroke:

1. **Global Chords** — `Ctrl+p`, `Ctrl+f`, Zoom (`Ctrl+=/-/0`)
2. **Active Modal** — Finder / Grep / Theme Picker / Command Palette
3. **FileExplorer** — tree navigation / file open
4. **HomeScreen** — MRU / file picker routing
5. **VimEngine** — mode-aware dispatch (Normal / Insert / Visual / Command)
6. **EditorCanvas** — re-render

The first tier that consumes the key wins; lower tiers are skipped.

## 120 FPS Render & Cache Pipeline

```mermaid
flowchart LR
    subgraph cache["Zero-lag caching layers"]
        SC["SyntaxCache<br/>16-buffer LRU<br/>visible lines only"] --> WR[wrap::build_visual_rows]
        WR --> SLC["ShapedLineCache<br/>keyed by buffer_id, revision,<br/>logical_line, start_char, end_char,<br/>font_size"]
        SLC --> MC["MinimapCache<br/>keyed by buffer_id, revision<br/>250-bar stride"]
        MC --> CMC["CellMetricsCache"]
    end

    subgraph paint["GPUI paint pass"]
        CMC --> TEXT["Shape text runs<br/>TextRun byte lengths sum<br/>to sanitized length"]
        TEXT --> FRAME["Composite frame<br/>@ 120 FPS"]
    end

    style SC fill:#1e1e2e,stroke:#45475a,color:#89b4fa
    style SLC fill:#1e1e2e,stroke:#45475a,color:#89b4fa
    style MC fill:#1e1e2e,stroke:#45475a,color:#89b4fa
    style CMC fill:#1e1e2e,stroke:#45475a,color:#89b4fa
```

Every frame paints only visible lines. `SyntaxCache` holds a 16-buffer LRU of highlighted spans. `ShapedLineCache` keys shaped glyph runs by `(buffer_id, revision, logical_line, start_char, end_char, font_size)` so scrolling reuses shaped runs. `MinimapCache` keys by `(buffer_id, revision)` at a 250-bar stride. `CellMetricsCache` holds per-font cell metrics. `Buffer::line_str()` never returns `\n`/`\r`, and every `shape_line` call defensively strips `\r`/`\n` and skips empty strings.

## Theme & `.meow/` Config Resolution

```mermaid
flowchart TD
    RT[Runtime session<br/>:set / :theme / :theme <id>] -->|highest| WIN[Active config]
    WC[<workspace>/.meow/<br/>config.toml] --> WIN
    GU[~/.config/meow/<br/>config.toml] --> WIN
    BD[Built-in opinionated<br/>defaults] --> WIN

    VS[VS Code .json theme<br/>~/.config/meow/themes/<br/>&lt;workspace&gt;/.meow/themes/] -->|import + convert| TH[ThemeDef registry]
    TH --> WC
    TH --> GU

    XDG[$XDG_STATE_HOME/meow/<br/>state.toml<br/>~/.local/state/meow/state.toml] -->|MRU + last_workspace| RT

    WIN -->|applies| APP[meow EditorView]
    style WIN fill:#1e1e2e,stroke:#45475a,color:#89b4fa
    style APP fill:#1e1e2e,stroke:#45475a,color:#89b4fa
```

**Precedence (highest wins):** Runtime `:set`/`:theme` > `<workspace>/.meow/config.toml` > `~/.config/meow/config.toml` > Built-in defaults. VS Code `.json` themes are stripped of comments/trailing commas, parsed with `serde_json`, and converted to `ThemeDef`. `.meow/` is created lazily only on explicit user action — never auto-created on open. Personal session state lives in XDG state, never inside the repo.

## Contributor Standards

### File-size discipline

Every production `.rs` file under `crates/*/src/` must respect the size caps:

| Target | Hard cap |
|--------|----------|
| `<= 250 LOC` | `300 LOC` |

Split oversized modules into single-responsibility files (see `AGENTS.md` for the per-crate file breakdown). Enforce with:

```sh
find crates -name '*.rs' -path '*/src/*' -exec wc -l {} + | sort -n | awk '$1 > 300'
```

No file may exceed 300 LOC.

### Clean commit convention

Use conventional commits, scoped by crate/area:

- `feat(...)` — new feature
- `fix(...)` — bug fix
- `perf(...)` — performance improvement
- `docs(...)` — documentation only
- `refactor(...)` — code refactor (no behavior change)
- `test(...)` — adding or fixing tests
- `chore(...)` — tooling / maintenance

Scope prefixes: `ui`, `engine`, `core`, `app`, or `docs` / `chore` for cross-cutting changes.

Examples:

```
feat(ui): add theme picker modal with live preview
fix(engine): correct visual-line wrap on soft-wrap toggle
perf(core): rope-based slice for Buffer::line_str
docs: add flagship README and Mermaid-rich CONTRIBUTING.md
```

## Verification Workflow

Every change must pass the mandatory QA gate with **zero warnings** before committing:

```sh
./scripts/qa.sh
```

The script runs, in order:

1. `cargo fmt --check`
2. `cargo clippy --workspace -- -D warnings`
3. `cargo test --workspace` — unit tests, Vim Tutor E2E, feature E2E, and the 2,000-step invariant fuzzer (1,235 offline tests + 109/109 `nvim_oracle`; live NVIDIA tests are `#[ignore]`d)
4. `cargo build -p meow-app`
5. LOC audit: every file under `crates/*/src/` must be `<= 300 LOC`

If anything fails:

1. Fix the failure (compiler error, clippy warning, test failure, LOC violation).
2. Add a regression test for the bug in `crates/meow-engine/tests/` so it cannot regress silently.
3. Re-run `./scripts/qa.sh` until it exits `0` cleanly.

Only after `./scripts/qa.sh` exits `0` may you commit. **Local commits only — no `git push`, `git remote`, or `gh` CLI commands.**

## Visual QA Harness

```bash
python3 scripts/visual_qa.py             # debug build
python3 scripts/visual_qa.py --release   # release build
python3 scripts/visual_qa.py --sync-docs # capture + sync screenshots to docs/screenshots/
```

The harness launches `meow` under Hyprland/Wayland, captures each key UI state (Home, Editor, Live Grep, Theme Picker, Command Palette, etc.), asserts zero panics, responsiveness, non-blank PNGs, and no black voids. It then syncs verified screenshots to `docs/screenshots/`.

The brand logo (`docs/screenshots/logo.svg`, `meow-logo.svg`,
`meow-logo-light.svg`) is exported from `scripts/visual_qa.py` via
`export_cat_logo()` on `--sync-docs`. It uses the cat-terminal (`>_`) mark in
Midnight `#171B24`, Mint `#A6F0C6`, and Off-white `#F1F4F8`, with dark- and
light-mode lockups, so it stays crisp on both GitHub Dark and Light. The
authored SVGs are never overwritten by screenshot captures.

## Visual QA Gallery & Demo Recordings

All verified screenshots captured from the isolated Hyprland `meow-qa` output live in `docs/screenshots/` and all live-motion demo recordings live in `docs/media/`. Contributors should visually compare affected surfaces before opening a PR.

### Live-Motion Demo Recordings

<p align="center">
  <img src="docs/media/meow_preview.gif" width="760" alt="meow live-motion QA preview" />
</p>

| Preview | Purpose & 1080p MP4 |
|---------|---------------------|
| <img src="docs/media/meow_preview.gif" width="380" alt="Flagship demo preview"/> | **Flagship Demo** — 29.4s 1080p 30fps live-motion demo (dip-to-dark `#0d1117` transitions).<br/>[meow_demo.mp4](docs/media/meow_demo.mp4) · [meow_preview.gif](docs/media/meow_preview.gif) |
| <img src="docs/media/features/01_smart_coding_and_multilang_lsp.gif" width="380" alt="Smart coding and multi-language LSP"/> | Smart indentation, auto-pairs, LSP completion/hover/diagnostics, multi-language tabs.<br/>[01_smart_coding_and_multilang_lsp.mp4](docs/media/features/01_smart_coding_and_multilang_lsp.mp4) |
| <img src="docs/media/features/02_luna_ai_live_nvidia.gif" width="380" alt="Luna AI live NVIDIA NIM"/> | Real live NVIDIA NIM inference, `@focus` picker, thinking stream, Markdown table, Skills.<br/>[02_luna_ai_live_nvidia.mp4](docs/media/features/02_luna_ai_live_nvidia.mp4) |
| <img src="docs/media/features/03_power_workflow_git_grep_split_themes.gif" width="380" alt="Power workflow"/> | Fuzzy Finder, dark-on-mint Live Grep, Split Editor, single-sidebar Source Control, Command Runner, Previews, Themes.<br/>[03_power_workflow_git_grep_split_themes.mp4](docs/media/features/03_power_workflow_git_grep_split_themes.mp4) |
| <img src="docs/media/features/01_vim_editing_and_motions.gif" width="380" alt="Vim editing and motions"/> | Modal Vim motions, beam caret, yank/paste, undo/redo, `/` search, `:line` jump.<br/>[01_vim_editing_and_motions.mp4](docs/media/features/01_vim_editing_and_motions.mp4) |
| <img src="docs/media/features/02_navigation_and_search.gif" width="380" alt="Navigation and search"/> | Fuzzy Finder, Live Grep, File/Workspace Symbols, Go to Line, Keybindings sheet.<br/>[02_navigation_and_search.mp4](docs/media/features/02_navigation_and_search.mp4) |
| <img src="docs/media/features/03_git_and_command_runner.gif" width="380" alt="Git and Command Runner"/> | Source Control commit input and bottom Command Runner / Problems / TODOs drawer.<br/>[03_git_and_command_runner.mp4](docs/media/features/03_git_and_command_runner.mp4) |
| <img src="docs/media/features/04_lsp_and_diagnostics.gif" width="380" alt="LSP and diagnostics"/> | Diagnostics squiggles, Hover card, Rename prompt, Problems Drawer.<br/>[04_lsp_and_diagnostics.mp4](docs/media/features/04_lsp_and_diagnostics.mp4) |
| <img src="docs/media/features/05_luna_ai_full_workflow.gif" width="380" alt="Luna AI full workflow"/> | Full Luna dock workflow: `@file`, tool traces, Markdown, `PendingDiff`, Skills, Settings.<br/>[05_luna_ai_full_workflow.mp4](docs/media/features/05_luna_ai_full_workflow.mp4) |
| <img src="docs/media/features/06_previews_splits_and_themes.gif" width="380" alt="Previews, splits, and themes"/> | Split Editor focus bar, Markdown Preview, Image Preview, theme cycling.<br/>[06_previews_splits_and_themes.mp4](docs/media/features/06_previews_splits_and_themes.mp4) |

### Reference Screenshot Matrix (All 39 QA Captures + Brand Assets)

| Area | Captures |
|------|----------|
| **Core & Themes** | [home.png](docs/screenshots/home.png) · [home_explorer.png](docs/screenshots/home_explorer.png) · [editor_dark.png](docs/screenshots/editor_dark.png) · [04_editor_visual.png](docs/screenshots/04_editor_visual.png) · [07_tutor.png](docs/screenshots/07_tutor.png) · [theme_picker.png](docs/screenshots/theme_picker.png) · [editor_light.png](docs/screenshots/editor_light.png) · [21_light_command_palette.png](docs/screenshots/21_light_command_palette.png) |
| **Previews** | [markdown_preview.png](docs/screenshots/markdown_preview.png) · [image_preview.png](docs/screenshots/image_preview.png) · [binary_preview.png](docs/screenshots/binary_preview.png) |
| **Navigation & Search** | [05_fuzzy_finder.png](docs/screenshots/05_fuzzy_finder.png) · [live_grep.png](docs/screenshots/live_grep.png) · [command_palette.png](docs/screenshots/command_palette.png) · [29_find_replace.png](docs/screenshots/29_find_replace.png) · [32_symbols_sheet.png](docs/screenshots/32_symbols_sheet.png) · [36_ws_symbols.png](docs/screenshots/36_ws_symbols.png) · [35_keybindings_sheet.png](docs/screenshots/35_keybindings_sheet.png) |
| **Splits, Git & Drawer** | [30_split_editor.png](docs/screenshots/30_split_editor.png) · [33_git_panel.png](docs/screenshots/33_git_panel.png) · [34_command_runner.png](docs/screenshots/34_command_runner.png) · [31_problems_drawer.png](docs/screenshots/31_problems_drawer.png) |
| **LSP & Dialogs** | [15_lsp_diagnostics.png](docs/screenshots/15_lsp_diagnostics.png) · [16_lsp_completion.png](docs/screenshots/16_lsp_completion.png) · [17_lsp_hover.png](docs/screenshots/17_lsp_hover.png) · [18_lsp_rename.png](docs/screenshots/18_lsp_rename.png) · [19_unsaved_dialog.png](docs/screenshots/19_unsaved_dialog.png) · [20_save_as_dialog.png](docs/screenshots/20_save_as_dialog.png) |
| **Luna AI Dock** | [luna_dock.png](docs/screenshots/luna_dock.png) · [22_luna_gate.png](docs/screenshots/22_luna_gate.png) · [23_luna_plan.png](docs/screenshots/23_luna_plan.png) · [24_luna_agents.png](docs/screenshots/24_luna_agents.png) · [25_luna_human.png](docs/screenshots/25_luna_human.png) · [26_luna_media.png](docs/screenshots/26_luna_media.png) · [27_luna_light.png](docs/screenshots/27_luna_light.png) · [28_luna_diff.png](docs/screenshots/28_luna_diff.png) · [37_luna_chat_trace.png](docs/screenshots/37_luna_chat_trace.png) · [38_luna_mention.png](docs/screenshots/38_luna_mention.png) · [39_luna_skills.png](docs/screenshots/39_luna_skills.png) |
| **Brand SVGs** | [logo.svg](docs/screenshots/logo.svg) · [meow-logo.svg](docs/screenshots/meow-logo.svg) · [meow-logo-light.svg](docs/screenshots/meow-logo-light.svg) |

## Adding a Test or Modal

### New modal

1. Implement the modal UI in `crates/meow-ui/src/modal_shell.rs` (shared floating modal chrome: backdrop scrim, rounded card, search header, list rows, footer keycap hints).
2. Wire the modal into the keymap dispatcher in `crates/meow-ui/src/keymap.rs` so it sits in the 6-tier input chain (between Global Chords and FileExplorer).
3. Add a `MEOW_QA_ACTION` scenario in `scripts/visual_qa.py` and a matching screenshot sync entry so the modal is captured on every QA run.
4. Add unit coverage in `crates/meow-engine/tests/` and re-run `./scripts/qa.sh`.

### New `nvim_oracle` parity case

Add the case to the oracle harness driving `nvim --headless`, capture the expected post-keystroke buffer/cursor state, and implement the matching Vim-engine behavior. All 109/109 parity cases must continue to pass.

## License

This project is licensed under the [MIT License](LICENSE).

Copyright (c) 2026 Sachin Chandra Yadav.
