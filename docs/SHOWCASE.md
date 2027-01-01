# v0.2.0 Visual Showcase

A structured index of every `v0.2.0` media asset captured for `meow`, ready to drop straight into docs, blog posts, release notes, or social posts.

All screenshots are crisp `1920×1080` PNGs. All videos are silent `1920×1080`, `30 fps`, H.264 (`libx264`, `yuv420p`, `-movflags +faststart`), with **zero audio streams**. Each video ships with a paired optimized animated GIF preview (`960px` wide, `12–15 fps`, `≤ 4 MB`).

Captured headlessly against `meow v0.2.0` with isolated `XDG_CONFIG_HOME` / `XDG_STATE_HOME` (Sachin's real `~/.config/meow/` keys and sessions are never touched).

## Screenshots (`docs/screenshots/`)

### Core hero

| File | Resolution | Caption |
|------|------------|---------|
| `docs/screenshots/home.png` | 1920×1080 | Home Screen with Settings, Keyboard Shortcuts, and the `v0.2.0` footer |
| `docs/screenshots/editor_dark.png` | 1920×1080 | Full workbench — `meow-corporate-dark` |
| `docs/screenshots/editor_light.png` | 1920×1080 | Full workbench — `meow-corporate-light` |
| `docs/screenshots/command_palette.png` | 1920×1080 | Fuzzy substring highlight + category prefixes + keybinding hints |
| `docs/screenshots/theme_picker.png` | 1920×1080 | 13+ themes with `meow-corporate-dark` / `meow-corporate-light` |
| `docs/screenshots/luna_dock.png` | 1920×1080 | Calm corporate AI dock — Context Chips + telemetry footer + `New Chat` / `History` / `Export MD` |

### New `v0.2.0` feature showcase

| File | Resolution | Caption |
|------|------------|---------|
| `docs/screenshots/40_corporate_dark_sticky_scroll.png` | 1920×1080 | Sticky Scroll — pinned scope header + breadcrumbs + overview-ruler scrollbar + Status Bar |
| `docs/screenshots/41_tab_context_menu_splits.png` | 1920×1080 | Draggable split panes + tab right-click context menu + duplicate-basename disambiguation + pinned tab |
| `docs/screenshots/42_project_search_replace.png` | 1920×1080 | `Ctrl+Shift+H` Project Search & Replace sidebar — include/exclude globs + highlighted matches |
| `docs/screenshots/43_multi_cursor_folding_minimap.png` | 1920×1080 | Multi-cursor (`[N cursors]`) + code folding + 120 FPS density minimap |
| `docs/screenshots/44_word_level_split_diff.png` | 1920×1080 | `Unified | Split` side-by-side word-level diff view |
| `docs/screenshots/45_git_history_inline_blame.png` | 1920×1080 | Source Control `History` commit log + inline Git blame annotation |
| `docs/screenshots/46_runner_tasks_ansi_links.png` | 1920×1080 | Auto-detected Tasks dropdown + ANSI Command Runner clickable `file:line:col` links |
| `docs/screenshots/47_settings_byok_enterprise.png` | 1920×1080 | Settings `AI & BYOK` Control Center — provider selector, masked key, env-var fallback, Local-Only Mode, FIM toggle, Test Connection |
| `docs/screenshots/48_inline_ctrl_k_slash_prompts.png` | 1920×1080 | Inline `Ctrl+K` AI Edit bar + `/` Slash Prompt picker (`/review`, `/security`, `/refactor`, `/tests`, `/docs`) |
| `docs/screenshots/49_luna_context_shield_mention.png` | 1920×1080 | Luna `@file` mention picker + Context Chips + Context Shield protection |
| `docs/screenshots/50_outline_and_ws_symbols.png` | 1920×1080 | Document Outline sidebar + `Ctrl+T` Workspace Symbol Search (`#`) |
| `docs/screenshots/51_zen_mode.png` | 1920×1080 | Distraction-free Zen Mode (`F11`) |
| `docs/screenshots/52_responsive_compact_half_tile.png` | 960×1080 | Compact half-tile — priority-collapsing Status Bar, truncated breadcrumbs, uncrushed editor canvas |
| `docs/screenshots/53_responsive_quarter_tile.png` | 960×540 | Compact + ShortHeight quarter-tile — ≤ 1 Sticky Scroll row, clamped overlays, zero clipped controls |
| `docs/screenshots/54_multi_tab_runner_perf_hud.png` | 1920×1080 | Multi-Tab Command Runner (2 tabs, ANSI output, clickable links) + opt-in Performance HUD (FPS / ms / buffers / LSP) |
| `docs/screenshots/55_inlay_hints_and_rulers.png` | 1920×1080 | Column ruler (`100`) + LSP Inlay Hints on a clean corporate code viewport |
| `docs/screenshots/56_recent_projects_and_todos.png` | 1920×1080 | `Ctrl+R` Recent Projects fuzzy sheet + bottom-drawer `TODOs` tab (TODO / FIXME / HACK / NOTE) |
| `docs/screenshots/57_scratchpad_json_pretty.png` | 1920×1080 | Ephemeral `Scratch-1` buffer with `SCRATCH` status-bar pill + pretty-printed JSON |
| `docs/screenshots/58_system_health_modal.png` | 1920×1080 | Corporate System & Workspace Health modal (`Help: System Health & Diagnostics` + `Copy Sanitized Report`, zero secrets) |

## Videos & GIF previews (`docs/media/features/`)

| File | Duration | Resolution | FPS | Audio streams | Size | GIF preview | GIF size |
|------|----------|------------|-----|---------------|------|-------------|----------|
| `docs/media/features/v020_01_corporate_workbench.mp4` | ~12s | 1920×1080 | 30 | 0 | ~699 KB | `v020_01_corporate_workbench.gif` | ~363 KB |
| `docs/media/features/v020_02_search_multicursor_symbols.mp4` | ~12s | 1920×1080 | 30 | 0 | ~838 KB | `v020_02_search_multicursor_symbols.gif` | ~421 KB |
| `docs/media/features/v020_03_git_diff_and_runner.mp4` | ~12s | 1920×1080 | 30 | 0 | ~495 KB | `v020_03_git_diff_and_runner.gif` | ~402 KB |
| `docs/media/features/v020_04_enterprise_byok_ai.mp4` | ~12s | 1920×1080 | 30 | 0 | ~413 KB | `v020_04_enterprise_byok_ai.gif` | ~348 KB |
| `docs/media/features/v020_05_full_tour_highlight.mp4` | ~40s | 1920×1080 | 30 | 0 | ~1.85 MB | `v020_05_full_tour_highlight.gif` | ~994 KB |
| `docs/media/features/v020_06_responsive_and_pro_tools.mp4` | ~14s | 1920×1080 | 30 | 0 | ~268 KB | `v020_06_responsive_and_pro_tools.gif` | ~131 KB |

### Feature descriptions

1. **`v020_01_corporate_workbench`** (~12s) — Home Screen → Meow Corporate Dark ↔ Light theme switch → Explorer live filter + breadcrumbs → Sticky Scroll + draggable split panes + tab context menu.
2. **`v020_02_search_multicursor_symbols`** (~12s) — `Ctrl+Shift+H` Project Search & Replace → `Ctrl+D` Multi-Cursor → `Ctrl+T` Workspace Symbol Search (`#`) → Jump History (`Alt+Left`/`Alt+Right`).
3. **`v020_03_git_diff_and_runner`** (~12s) — Source Control `Changes | History` commit inspector → `Unified | Split` word-level diff toggle → Inline Git Blame → Auto-detected Tasks + ANSI Command Runner clickable `file:line:col` jump.
4. **`v020_04_enterprise_byok_ai`** (~12s) — Settings `AI & BYOK` Control Center (Local-Only toggle, masked key) → Luna dock `@file` picker + Context Chips → `Ctrl+K` inline slash prompts (`/review`, `/security`) → `New Chat` / `History` / `Export MD`.
5. **`v020_05_full_tour_highlight`** (~40s) — Concatenated highlight reel of the cleanest moments from clips 01–04 and 06; zero dead air, zero abrupt cutoffs. Ideal for the README hero, docs, and social sharing.
6. **`v020_06_responsive_and_pro_tools`** (~14s) — Wave 17–20 highlights: Multi-Tab Command Runner + opt-in Performance HUD toggle → `Ctrl+R` Recent Projects fuzzy sheet + bottom-drawer `TODOs` tab → `Ctrl+Alt+N` Scratchpad with pretty-printed JSON → `Help: System Health & Diagnostics` sanitized modal.

## Capture pipeline

- `scripts/record_v020_media.py` — reproducible headless capture script (screenshots, videos, GIF previews, and asset verification).
- `scripts/visual_qa.py --sync-docs` — per-scenario Hyprland headless screenshot sync used by the existing asset set.

## Usage

Embed a GIF inline (fast, ≤ 4 MB) and link to the MP4 for the full-quality silent 1080p version:

```markdown
<a href="docs/media/features/v020_01_corporate_workbench.mp4">
  <img src="docs/media/features/v020_01_corporate_workbench.gif" width="800" alt="v0.2.0 Corporate Workbench" />
</a>
```

Or drop a screenshot directly:

```markdown
<img src="docs/screenshots/47_settings_byok_enterprise.png" width="760" alt="AI & BYOK Control Center" />
```

All assets are silent (no audio track), so they're safe for autoplay previews and social timelines.
