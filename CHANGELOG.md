# meow CHANGELOG

All notable changes to meow are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/), and this
project adheres to [Semantic Versioning](https://semver.org/).

## [0.2.0] - 2026-12-29

### Added
- **Corporate Sharp-Grid visual system**: `meow-corporate-dark`/`meow-corporate-light` theme pair (neutral slate/graphite, slate-blue accent, WCAG AA text), strict `0px` corners (`.rounded_none()`), crisp `1px` dividers, zero hardcoded hex/RGB colors in meow-ui chrome. `meow-corporate-dark` is the signature default theme.
- **Home Screen quick actions**: Settings and Keyboard Shortcuts chips alongside Open Folder / New File, plus a Version & Docs footer using `env!("CARGO_PKG_VERSION")`.
- **Atomic config writes**: `meow_engine::config::write_config` writes to a temp sibling and renames, so a crash never leaves a partially-written config.

### Changed — Wave 22: Pure Polish, Craft & Hardening (zero new features)
- **Visual**: crisp `1px` dividers and `0px` corners enforced across chrome; replaced the picker scrim's hardcoded black with a theme-derived token; added `cursor_pointer()` to buffer tabs, scrollbar track, and picker backdrop; resize sashes now show proper row/column-resize cursors (drawer, split-pane, sidebar).
- **Keyboard / focus**: wrap-around `Up`/`Down` (and `Ctrl+P`/`Ctrl+N`) navigation for Branch Switcher, Recent Projects, Recent Workspaces, Go-to-Symbol, Snippets, Keybindings, Ex Suggest, and `@file` mention picker, each scrolling the selected row into view.
- **Safety**: removed panic paths on malformed input — UTF-8-safe token extraction in LSP/local completion, bounds-checked LSP completion-item indexing, panic-free fuzzy matching, and safe char-boundary access in editor input handling.
- **Perf**: indent auto-detection and line-ending detection are now gated by `LargeFileMode` so they skip full-buffer scans on large files, protecting the 120 FPS render path.

### Changed — Wave 23: Deep Polish Round 2 (zero new features)
- **Sharp-grid seam audit**: split-pane focus bar and Luna dock focus bar reduced from `2px` to crisp `1px` hairlines; all chrome confirmed `.rounded_none()` with single `theme.border_subtle` dividers.
- **Toast/error/empty-state copy**: replaced raw `unwrap_err()` / leaked internal error strings in JSON transform and git stash toasts with calm, actionable corporate messages; verified all panel empty states use `theme.text_muted` with compact, uniform wording.
- **Panic hardening**: added regression tests covering multi-byte (emoji/CJK) byte-slicing safety in word-occurrence scanning, confirming no panics on external/UTF-8 input.
- **WCAG AA theme tests**: added relative-luminance/contrast-ratio verifier in `meow-core`; `meow-corporate-dark` and `meow-corporate-light` primary text >= 4.5:1 on canvas and panel backgrounds, and all 13 built-in themes have non-degenerate foreground/background contrast.

### Changed — Wave 24: Deep Polish Round 3 (zero new features)
- **Uniform text-input ergonomics**: shared `input_editing` helpers (`paste_into`, `delete_word_backward`, `collapse_newlines`) now exposed and reused across Find & Replace, Project Search, Git Commit, Save As, and Command Palette — `Ctrl+V` paste strips embedded `\r`/`\n`, `Ctrl+Backspace` deletes the previous word (UTF-8 safe), and `Home`/`End`/`Left`/`Right` navigation is consistent in every input field.
- **Input hardening**: `Ctrl+A`/`Home`/`End`/`Left`/`Right` cursor navigation in the shared field handler; no focus trap or panic on empty submit across modals.
- **120 FPS render hot-path**: `canvas_painting::paint_row_owned` no longer clones the line text per frame when there's no horizontal scroll, removing a redundant per-frame `String` allocation from the tight viewport loop.
- **Cross-feature integration test**: added `integration_undo_redo_autopairs` covering editing + auto-pairs + undo/redo round-trips with UTF-8 integrity and cursor-bounds checks.
- **Docs & asset-link audit**: every relative Markdown/image/video link in `README.md`, `CONTRIBUTING.md`, and `docs/SHOWCASE.md` verified to resolve; confirmed no stale `v0.1.0` references and the 13-theme/default `meow-corporate-dark` claims match the live codebase.

### Changed — Wave 25: Deep Architectural Refactor (zero new features)
- **Shared atomic I/O (`meow-core::fs_atomic`)**: single rock-solid, unit-tested `write_atomic` / `write_atomic_private` (temp-sibling write + fsync + rename, parent-dir creation, Unix `0600` option) replaces the duplicated temp+rename logic in `Buffer::save`/`save_as`, `meow_engine::config::write_config`, workspace sessions, recent-workspaces, `luna.toml`, and Luna session store. Zero leftover `.tmp` files on success or failure.
- **Unified AI SecurityGate (`meow-luna::security::SecurityGate`)**: every outbound AI request funnels through `prepare_outbound(...)` enforcing, in strict deterministic order, `Policy` (`disable_ai` → `allowed_providers`), Local-Only loopback URL validation, `ContextShield` file-path blocking, and `redact_secrets` scrubbing — with `redacted_count` surfaced for the footer badge and `ai_usage.jsonl`. Wired into `LunaEngine::start_turn` (Chat / `Ctrl+K`) with identical error messages; unit-tested end-to-end.
- **Shared list navigation (`meow-core::list_nav::move_selection_wrap`)**: one correct wrap-around selection helper replaces hand-rolled modulo/if-else blocks across pickers; unit-tested (empty, single-item, forward/backward wrap, stale-index clamp).
- **Shared corporate UI component kit (`meow-ui::components`)**: `buttons` (primary/secondary/danger/icon), `chrome` (panel header, badge, empty state, modal card), and `list_row` (compact selectable row) — all strict `0px` corners, `1px` `theme.border` hairlines, `theme.*` tokens only, zero hardcoded chrome colors.
- **Crate boundary**: `meow-luna` now depends on `meow-core` (pure, inward-only) so `fs_atomic` is reusable by both `meow-engine` and `meow-luna`.
- **Dead code**: removed `Buffer::write_atomic` duplicate and unnecessary `#[allow]`/`field_reassign` patterns; all clippy/lint warnings eliminated.

### Changed — Wave 26: Complete Refactor Migrations (zero new features)
- **Picker migration**: every hand-rolled wrap-around selection block replaced with `meow_core::list_nav::move_selection_wrap` across the branch switcher, recent projects, recent workspaces, snippets, go-to-symbol, keybindings, ex-suggest, `@file` mention picker, command palette, and theme picker — one correct, unit-tested wrap rule everywhere.
- **Component kit**: `meow-ui::components` chrome (empty state) wired into real call sites so no kit component sits unused; strict `0px` corners, `1px` theme-derived dividers, zero new hardcoded hex/RGB chrome colors.
- **EditorView decomposition**: `EditorView` split into cohesive sub-structs in `view/state_groups.rs` — `WorkbenchLayout` (sidebar/split resizer drag state), `NavUiState` (inlay hints, sticky-scroll/minimap/perf-HUD toggles), and `KeymapUiState` (user keymaps + conflicts) — initialized via `Default`/`new()` in `view_startup.rs`, identical behavior.
- **LOC headroom**: tight `290–300 LOC` files reviewed; all `crates/*/src/**/*.rs` verified at `<= 300 LOC` (zero exceptions), with no behavior or visual change.

### Changed — Wave 27: Finish components/ Migration, Split 300-LOC Files & Dead-Code Cleanup (zero new features)
- **Component kit migration**: wired `meow-ui::components` chrome into real call sites across `explorer/header` (icon buttons), `explorer/delete_modal` (danger/secondary buttons), `git_sidebar/overlays` (discard modal buttons + close icon), `luna/dock_header` (icon buttons), `luna/dock_footer` (badges), `luna/diff_hunks` (accept/reject hunk buttons), `runner_buttons` (send-to-luna/stop/clear/close), and `todos_panel` (empty states) — strict `0px` corners, `1px` theme-derived dividers, zero new hardcoded hex/RGB chrome colors, zero behavior/visual change.
- **LOC headroom**: split the tight `view_render.rs`, `view_render_overlays.rs`, `view_qa_lsp.rs`, `runner/link_parser.rs`, and `overlays/goto_line.rs` (each previously at 300 LOC) into cohesive sibling submodules (`view_cell_metrics`, `view_render_find`, `view_qa_lsp_dispatch`, `link_parser_tests`, `goto_line_parser`, `view_qa_lsp_tests`), all now `<= 275 LOC` with `>= 25` lines of permanent headroom.
- **Dead code**: removed unnecessary `#[allow(dead_code)]` and dead helpers across crates; `cargo clippy --workspace --all-targets -- -D warnings` stays at zero warnings.
- **Crate boundary**: confirmed `meow-ui` has zero `meow-luna` dependency; all inward-only crate boundaries hold.


### Added — Wave 20: Smart Auto-Close/Indent, Case/JSON Transforms, Scratch Buffers & System Health
- **Smart typing (Insert mode only)**: auto-close pairs `()[]{}""''``, skip-over on repeated closer, pair-backspace on empty pairs, surround selection, `don't` apostrophe skip (quote preceded by alphanumeric), UTF-8-safe. `editor.autopairs` default `true` with Settings toggle.
- **Smart Auto-Indent on `Enter`**: empty-pair expansion `{|}` → indented 3-line block, doc-comment and Markdown list continuation.
- **Case & JSON transforms (Command Palette)**: `Edit: Transform to lowercase`, `Edit: Pretty-Print JSON`, `Edit: Minify JSON` (line/column toast on invalid JSON, buffer unmodified), plus existing snake/camel/upper/kebab.
- **Ephemeral scratch buffers** (`Ctrl+Alt+N` + palette + Home Screen): untitled `Scratch-N` buffers marked `is_scratch`, no "Save changes?" nag unless explicitly saved, with a muted `SCRATCH` status-bar pill.
- **System & Workspace Health modal** (`Help: System Health & Diagnostics`): 0px-corner clamped scrollable summary (app/build, config/security, LSP, AI/governance) with one-click `Copy Sanitized Report` (guaranteed zero API keys, secrets, prompts, or file contents; unit-tested sanitization).

### Added — Wave 2: Workbench, Tabs, Canvas & Status Bar UX parity
- **Draggable bottom drawer & sidebar resizers**: `1px` visual / `4px` hit-target sashes, clamped and highlighting to `theme.accent` while dragged. Keyboard toggles: `Ctrl+J` (bottom drawer) and `Ctrl+B` (sidebar).
- **Breadcrumbs bar clickable parents**: parent segments copy the cumulative path to the clipboard + status toast.
- **Smart tab bar**: duplicate-basename disambiguation, dirty dot → close `×` on hover, middle-click to close, pinned tabs sorted left with a pin indicator. Pure `tab_disambiguation::disambiguate` helper unit-tested.
- **Tab right-click context menu**: Close / Close Others / Close to the Right / Close Saved / Pin-Unpin / Split Right / Copy Relative Path / Reveal in Explorer, crisp `0px`-corner `1px`-bordered floating menu (unit-tested).

### Added — Wave 3: LOC Cleanup, Overview Ruler, Fuzzy Highlight & Find/Replace Polish
- **Overview ruler vertical scrollbar**: thin `2px` tick marks for LSP errors/warnings/find matches/cursor line, plus draggable thumb; pure line-to-ratio mapping unit-tested.
- **Fuzzy match substring highlighting**: UTF-8 char-boundary-safe span splitting with category prefixes and right-aligned keybinding hints; `:line[:col]` quick jump.
- **Find & Replace polish**: `Ctrl+F`/`Ctrl+H` bar with match-case/whole-word/regex toggles, live `N of M` counter, invalid-regex safety (never panics).
- **Status bar**: clickable Errors/Warnings counter, `(N selected)` next to `Ln X, Col Y`, indentation, encoding (`UTF-8`), line ending (`LF`/`CRLF`).
- **Breadcrumbs bar, bracket matcher, indent detection & conversion, column ruler (`Alt+R`), Luna `/explain`, prompt history, smart `o`/`O` auto-indent, Go-to-Line (`Ctrl+G`/`Alt+G`), Ex-command suggestions, which-key pending-chord popup.**

### Added — Wave 4: Explorer, Source Control, Runner & LSP/Problems Polish
- **File Explorer**: header toolbar, inline live tree filter, right-click context menu, pure filename validation, Git status decorations with dirty-folder propagation.
- **Source Control**: commit subject live counter (`> 72` highlighted), Staged / Changes sections with Stage/Unstage/Discard/Open hover actions, click-to-jump unified Diff views with `theme.diff_*` tokens.
- **Command Runner**: `file:line[:col]` output link parser (unit-tested), Run / Re-run / Stop / Clear toolbar with exit-code + elapsed-time badge.
- **LSP & Problems**: completion kind badges + matched-prefix highlighting, viewport-clamped hover cards, Problems drawer with severity/text filters, diagnostics grouped by file, click-to-jump, `No problems detected` empty state.

### Added — Wave 5: Interactive Wiring, Shortcuts, Live Theme Preview & Zen Mode
- **Command Runner clickable diagnostics** and status badge in the drawer header.
- **Zen Mode** (`F11`): hides all chrome and centers the canvas, restoring exact prior visibility on exit.
- **Git branch switcher** (`Ctrl+Shift+B`), Git stash, code snippets, LF/CRLF toggle.
- **Live Config Hot-Reload**: `:reloadconfig` / Command Palette reloads `meow.toml` and `luna.toml` without restarting.

### Added — Wave 6: Final Interactive Polish (Explorer CRUD, Problems Filters, LSP Popups)
- **Explorer live inline create/rename/delete**: `a`/`A`/`r` with live validation; `d` opens a FocusStack delete confirmation naming the exact entry.
- **Problems drawer filters**: severity toggles (`All`/`Errors`/`Warnings`/`Info`) plus text substring filter, all pure and unit-tested.
- **Source Control discard confirmation** before `git restore`; unified diff click-through.
- **LSP completion popup & hover card polish**: kind badges, UTF-8-safe prefix highlight, viewport clamping.

### Added — Wave 7: Session Restore, Project Search & Replace, Document Outline & Code Folding
- **Session Restore**: crash-safe XDG state sessions (`$XDG_STATE_HOME/meow/sessions/`, never inside the project) via atomic temp-sibling write + rename. Restores tabs, cursor/scroll, split ratio, sidebar/drawer state; missing files skipped gracefully.
- **Project Search & Replace**: match case/whole word/regex (no panics), include/exclude globs, `.gitignore` awareness, binary skipping, dry-run planner, atomic per-file writes, confirmation modal, open-buffer sync.
- **Document Outline**: pure-Rust symbol extractor with `enclosing_symbol` resolution, Outline sidebar with kind badges, filter, active-symbol highlight, single-click jump.
- **Code Folding & Word Wrap**: `FoldState` (`toggle_fold`/`fold_all`/`unfold_all`), Vim `za`/`zM`/`zR`, gutter chevrons, `View: Toggle Word Wrap` (`Alt+Z`).

### Added — Wave 8: Project Search & Replace UI, Multi-Cursor UX & Panel Consistency
- **Project Search & Replace UI**: Search sidebar wiring with match case/whole word/regex toggles, glob inputs, per-file result groups with match badges, line numbers, highlighted match spans, single-click jump; `Replace in File`/`Replace All` via dry-run planner + confirmation modal.
- **Multi-Cursor UX**: `Ctrl+D`/`Ctrl+Shift+L`/`Alt+Click` with UTF-8-safe boundaries and deduplication; `[N cursors]` in the status bar; `Esc` collapses to primary.
- **Empty-state & FocusStack sweep**: uniform corporate empty states; every modal dismisses on `Esc` and restores focus.

### Added — Wave 9: Enterprise BYOK Configuration & Smart AI Workflows
- **BYOK Control Center**: `AI & BYOK` Settings section — provider selector (NVIDIA NIM, OpenAI, Anthropic, Gemini, Ollama, Custom), editable endpoint/model, secure masked key entry, env-var fallback badge, non-blocking "Test Connection".
- **Secure key storage**: BYOK keys only in XDG config (`~/.config/meow/luna.toml`), atomic write + rename, `0600` permissions — never in `.meow/`, never logged or shown raw.
- **Local-Only Mode**: enforces loopback-only (`localhost`/`127.0.0.1`/`::1`) at the provider/client boundary before any network call.
- **Smart AI Actions**: Explain / Refactor / Fix Diagnostics / Generate Unit Tests — bounded UTF-8-safe prompts reviewed via `PendingDiff` (Accept / Reject / Undo).
- **AI Commit Message**: "Draft with Luna" builds a conventional-commit prompt from the staged `git diff` (`<type>: <subject>`, `<= 72` chars).
- **Context chips & telemetry footer**: removable context chips, provider/model badge, `LOCAL ONLY` lock badge, session token count.

### Added — Wave 10: AI Differentiation & Reliability Hardening
- **Outbound Secret Redaction + `.meowignore` Shield**: secrets (`sk-`, `AKIA`, `ghp_`, Bearer, JWT, PEM) redacted to `[REDACTED_SECRET]` in `start_turn` before any provider call; sensitive files blocked from AI context with "Blocked by AI Context Shield" notice. Nothing auto-created in `.meow/`.
- **Inline `Ctrl+K` AI Edit + Slash Prompt Library**: floating edit bar with `/review`, `/security`, `/refactor`, `/tests`, `/docs` plus custom `.meow/prompts/*.md`, dispatched through Luna for `PendingDiff` accept/reject.
- **Quick Model Switcher**: clickable dock footer provider/model badge cycling BYOK profiles, persisted to `luna.toml`.
- **Zero-Content Usage Ledger**: one JSONL record per turn to `~/.local/state/meow/ai_usage.jsonl` (`0600`) with only `timestamp_utc`, `provider`, `model`, `local_only`, `prompt_tokens`, `completion_tokens`, `latency_ms`, `secrets_redacted`. `AI: Copy Usage Summary` aggregates turns, tokens by provider/model, and total secrets redacted.

### Added — Wave 12: Flagship IDE & AI Tier
- **Sticky Scroll scope calculator** (`meow-engine::sticky_scroll`): pure, zero-panic scope-stack computation from buffer lines + top-visible line, up to 3 enclosing parent scope headers (indentation/brace hierarchy), UTF-8 and minified-file safe; `sticky_scroll` config (default `on`), Settings toggle, and `View: Toggle Sticky Scroll` palette command.
- **Word-level intra-line diff engine** (`meow-core::diff`): UTF-8 char-boundary-safe, bounded LCS character diff that isolates changed tokens inside modified lines for crisp semantic tinting instead of flat line highlighting; unit-tested (insertions, deletions, replacements, multi-byte UTF-8, long-line cap).
- **Project task auto-discovery** (`meow-engine::tasks`): read-only scanner for `Cargo.toml` (`cargo check/test/build/clippy`), `package.json` scripts (`npm run <script>`), `Makefile` targets (`make <target>`), and `pyproject.toml` (`pytest`), never panics on malformed manifests; unit-tested.
- **ANSI SGR runner output** (`meow-ui::runner::ansi`): pure escape parser mapping standard SGR color/bold (`30–37`, `90–97`, `1`, `0`) onto semantic `theme.*` tokens (zero hardcoded hex), keeping clickable `file:line[:col]` diagnostic links working; integrated into Command Runner output rendering.
- **Command Runner history & Tasks**: Up/Down command-history navigation in the runner input, plus a Tasks dropdown that lists auto-discovered tasks and fills the runner input on selection; `Tasks: Run Task` palette command.
- **Config & settings**: `editor.sticky_scroll`, `editor.fim_enabled`, `editor.fim_debounce_ms` in `config.toml`; Settings toggles for Sticky Scroll and AI Inline Completions (FIM, opt-in default off); `fim_enabled` gated by `policy.toml`, ContextShield, and secret redaction before any AI call.

### Changed
- `view_input_extra.rs` LOC debt cleared (extracted shortcuts submodules, 301 → 38 LOC).
- `view_palette_actions.rs` reduced by extracting `view_palette_actions_view.rs`.
- Canvas text-row painting extracted to `canvas_painting::paint_text_rows`.
- `brackets`, `breadcrumbs`, `indent_detection` tests moved to integration test files (300 LOC cap).
- LSP `clientInfo` version now uses `env!("CARGO_PKG_VERSION")`.

### Fixed
- **Hardcoded color audit**: migrated remaining UI chrome onto `theme.*` tokens; zero hardcoded hex colors remain in meow-ui chrome.
- **Global mouse click/drag offset** via `CanvasHitBox` + 8px gutter breathing gap.
- **Stuck completion popup** and `start_col` duplication on accept.
- **Wayland/Hyprland punctuation key mappings** and multi-byte UTF-8 handling (`.chars().count()`).
- **Theme-unified syntax colors** across editor, minimap, Markdown code blocks; C/C++ token priority.
- **Dirty indicator cleared on clean disk reload**; stale status bar messages cleared on tab switch.
- **Explorer New file prompt**: rejects Ctrl/Alt modifier hijack, auto-dismisses on tab switch/canvas click.
- **Root container** `.size_full().min_w_0().overflow_hidden().bg(theme.bg_editor)` so tiling resizes never reveal grey margins.
- **Hover-to-close on dirty tabs**; hover tooltips + status feedback on explorer header buttons.
- **Panic-path hardening**: byte/char-index fixes in `redaction_patterns.rs` and `local_complete.rs` (no panics on multi-byte UTF-8).
- **Large-file guards**: `MAX_HIGHLIGHT_LINE_LEN` / `MAX_WORD_LINE_LEN` caps at 10,000.
- **LSP resilience**: `ServerExited` event on process death; stale-buffer completion ignored; popup dismissed on buffer close.
- **UTF-8 byte/char sweep**: `match_glob_str` uses `chars()`/`len_utf8()` (no panics on `café`, `→`, emoji).
- **Explorer filesystem guards**: rejects path traversal (`..`), NUL bytes, empty/whitespace-only names.

### Security
- **Enterprise `policy.toml` guardrail**: optional read-only `~/.config/meow/policy.toml` (never auto-created) with `force_local_only`, `allowed_providers`, and `disable_ai`; permissive default when missing/malformed; `POLICY` lock badge in the Luna dock header when active; enforced in `start_turn` before any network call.
- **Secret redaction expanded**: covers `Authorization: Bearer <token>`, PEM private key blocks, `.env`-style assignments, and JWTs across slash commands, context pills, session export, and session store persistence.
- **SessionStore path traversal guards**: rejects empty IDs and IDs containing `/`, `\`, `..`, or `\0`; `save` redacts title, plan graph, and decision log.
- **Verification policy**: `run_verification` gates through `validate_verification_command`, allows only explicit (program, subcommand) pairs, rejects shell metacharacters and blocked pairs.

### Added — Wave 14: Inline Git Blame, Jump History, Bookmarks, Minimap, LSP Actions & Checkpoints
- **Inline Git Blame** (`meow-engine::git_blame`): whole-file `git blame --line-porcelain` cached per `(file, buffer revision)` in a bounded LRU cache, rendered as a muted annotation at the end of the cursor line; `git toggle-inline-blame` / `setting.git-blame-inline` palette commands, plus per-line blame fetch and hunk extraction for split diffs.
- **Cross-file Jump History** (`Alt+Left`/`Alt+Right`): `Ctrl+O`/`Ctrl+I` jump list plus Alt-arrow navigation across files, with location push on jumps.
- **Gutter Bookmarks** (`meow-engine::bookmarks`): toggle/next/prev/clear bookmarks per file (wrapping), persisted on the workspace; palette commands `view.next-bookmark`/`view.prev-bookmark`/`view.clear-bookmarks`.
- **Opt-In Minimap**: minimap disabled by default, toggled via the `minimap` setting; width clamped so it never pushes the canvas off-screen.
- **LSP Actions**: `F2` rename symbol, `Ctrl+.` quick fix at the cursor, `Shift+Alt+F` format document, plus `format_on_save` running LSP formatting after atomic save.
- **Pre-AI Workspace Checkpoints** (`meow-engine::checkpoint`): bounded ring (last 10) of atomic file-content snapshots taken before AI `PendingDiff` multi-file edits, restorable atomically.
- **`@file` Mention Picker** (`luna/mention_picker.rs`): workspace-relative file autocomplete in the Luna composer, deduplicated context pills, and `ContextShield` blocking sensitive files from AI context.

### Added — Wave 15: Git History Inspector, Workspace Symbol Search, Snippets & Luna Multi-Session History
- **Git History / Commit Log & Diff Inspector** (`meow-engine::git_history`): `git log -n 100` parsed into structured `CommitEntry` (short/full hash, author, relative date, subject, refs), UTF-8 safe with zero panics on non-git folders; `git show --stat` changed-files listing and `git show <hash> -- <file>` unified diff for any commit.
- **Source Control `Changes | History` tabs**: crisp `0px`-corner tab switcher in the Source Control sidebar header; History view renders a live filter input + commit rows (short hash in `theme.accent`, subject, muted author + relative date + ref badges); clicking a commit expands its changed files, and clicking a changed file opens it in the existing Unified | Split word-level diff viewer.
- **Workspace-Wide Symbol Search (`Ctrl+T` / `#` prefix)**: `meow-engine::workspace_symbols` scans the workspace (`.gitignore`-aware, skips binaries/large files) with fuzzy prefix-boosted ranking and matched UTF-8 char indices; `Ctrl+T` and `#` inside the Command Palette open the symbol sheet showing kind badges (`fn`, `struct`, `enum`, `trait`, `class`, `mod`), highlighted name, and right-aligned dimmed `relative/path.rs:line`; selecting pushes to `JumpHistory` (`Alt+Left` returns) and jumps to the symbol definition.
- **Tab-Stop Snippet Engine** (`meow-engine::snippets`): parses `$1`, `$2`, `${1:placeholder}`, `$0` final stop, and escaped `\$` into expanded text + ordered stop byte/char ranges (UTF-8 safe); built-in snippets for Rust, TS/JS, Python, Go plus read-only `.meow/snippets.json` loading; `Edit: Insert Snippet` palette command and Insert-mode `Tab`/`Shift+Tab` stepping through active tab stops, `Esc` exits cleanly.
- **Compare Active File with Clipboard / Saved on Disk**: palette commands `Diff: Compare Active File with Clipboard` and `Diff: Compare Active File with Saved on Disk` open a read-only unified diff in the diff viewer.
- **Luna Multi-Session History & Export**: sessions persist atomically (temp-sibling write + rename, `0600` permissions) under `~/.local/state/meow/luna_sessions/` (never `.meow/`), secrets redacted before persisting; `create_session`, `list_sessions` (newest first), `load_session`, `delete_session`, and `export_markdown` (corporate Markdown transcript with provider/model header and redaction notice). Luna dock header gains `New Chat (+)`, `History` dropdown (switch/delete), and `Export MD` (copy to clipboard + toast).

### Added — Wave 16: Headless v0.2.0 Screenshots, 1080p Demo Videos & Docs Visual Refresh
- **Headless media capture pipeline** (`scripts/record_v020_media.py`): captures `1920×1080` screenshots, silent `1080p@30fps` H.264 MP4 feature videos, and optimized animated GIF previews (`960px`, `≤ 4 MB`) against `meow v0.2.0` using isolated `XDG_CONFIG_HOME` / `XDG_STATE_HOME` (real keys and sessions never touched).
- **12 refreshed screenshots** (`docs/screenshots/`): hero Home Screen, Corporate Dark/Light workbenches, Command Palette, Theme Picker, Luna Dock, plus the `v0.2.0` feature showcase (Sticky Scroll, Tab Splits & Context Menu, Project Search & Replace, Multi-Cursor & Folding, Word-Level Split Diff, Git History & Inline Blame, Command Runner & Tasks, AI & BYOK Control Center, Ctrl+K Slash Prompts, Luna `@file` Mention, Outline & Workspace Symbols, Zen Mode).
- **6 silent feature videos + paired GIF previews** (`docs/media/features/`): `v020_01`–`v020_04` (~12s each), `v020_06_responsive_and_pro_tools` (~14s), and the `v020_05_full_tour_highlight` reel (~40s), all `1920×1080`, `30 fps`, zero audio streams.
- **`docs/SHOWCASE.md`**: structured visual asset index with paths, resolutions, durations, file sizes, and captions for every `v0.2.0` screenshot, video, and GIF.
- **README**: hero demo and feature gallery now embed the new `v0.2.0` GIF previews (linking to full 1080p MP4s) and a `v0.2.0` Feature Showcase screenshot table.

### Added — Wave 17: Full Responsive Layout, Dynamic Window Scaling & Tiling-WM UX Overhaul
- **Pure responsive layout solver** (`crates/meow-ui/src/responsive/`): `ViewportTier` (Compact/Medium/Wide) + `ShortHeight` detection, `solve_workbench_layout(viewport_w, viewport_h, prefs)` recomputed from `window.bounds()` every frame, guaranteeing `rail + sidebar + editor + luna <= viewport_w` and `chrome + editor + drawer <= viewport_h`, a `260×140`px editor canvas floor, sidebar clamped to `0.35 * viewport_w`, Luna dock to `0.40 * viewport_w`, bottom drawer to `0.45 * viewport_h`, Compact-width mutual-exclusion (collapses the non-focused side panel, hides minimap), Short-height Sticky Scroll capped at 1 row and a tightened drawer. Fully unit-tested across 8 real resolutions (`640×480` to `3840×2160`).
- **Responsive modals & floating bars**: `clamp_modal_size(viewport_w, viewport_h, ideal_w, ideal_h, margin)` wired into every modal/sheet (Settings, Command Palette, Quick Open, Theme Picker, Go-to-Line, Delete/Git Discard/Save-As confirm, Git Diff Overlay) and floating editor bars (In-File Find/Replace, Ctrl+K), so nothing clips off-screen from `640×480` up. Diff view auto-falls back to `Unified` mode below 720px width; Settings narrows its category nav on Compact width.
- **Non-clipping chrome bars**: Tab Bar keeps `min_w_0()` + horizontal scroll + filename ellipsis; Breadcrumbs gained `truncate_breadcrumbs()` collapsing leading/middle segments so the active filename/symbol stay visible; Status Bar uses priority tiers (mode/branch/diagnostics/LnCol always; encoding/line-ending hidden < 900px; indent/LSP hidden < 700px), zero overlap down to 500px; Home Screen is responsive (`flex_wrap`, `min_w_0`, max-width centered card) clean on `640×480`, `960×540`, `1920×1080`, `4K`; panel toolbars/headers clamp with `min_w_0()` + `overflow_hidden()`.
- **Live resize & split-pane sync**: sidebar/drawer resizers clamp drag deltas against the live viewport; split panes enforce minimum widths on narrow windows; `CanvasHitBox` stays pixel-accurate after any resize.

### Added — Wave 18: Custom Keymap.toml, Multi-Tab Runner, External File Reload & Large-File Guard
- **Custom user keybindings** (`~/.config/meow/keymap.toml`): pure override loader & conflict detector (`crates/meow-engine/src/keymap_user/`) reading `[[bindings]]` entries (`key`, `action`, `context` ∈ {global, normal, insert, visual}), never crashing on malformed TOML (toast warning + fallback to defaults). `detect_conflicts()` flags duplicate `(context, key)` pairs. The keybindings sheet (`F1`) highlights overridden bindings with a `Custom` badge and conflicts with a `theme.warning` badge. Command Palette: `Keymap: Open keymap.toml` (creates a starter commented file atomically if missing and opens it) and `Keymap: Reload Keymap` (live reload + toast).
- **Multi-Tab Command Runner** (`crates/meow-ui/src/runner/`): up to 8 concurrent runner tabs, each owning its own ANSI-parsed output, clickable `file:line[:col]` links, exit status, elapsed time, and Up/Down history. Compact `0px`-corner tab strip in the drawer header with `+ New Tab` (capped at 8), active-tab underline/accent, per-tab status dot (`Running` / `Exit 0` / `Exit N`), and `×` close (always keeping at least 1 tab).
- **External file-change auto-reload & dirty conflict banner** (`crates/meow-engine/src/file_watch/`): pure detector tracking each open buffer's `(mtime, byte_len)`; checked on window focus and via poll. Clean buffers auto-reload from disk with cursor/scroll clamped to new bounds and a subtle toast (`Reloaded external change: <filename>`). Dirty buffers never get overwritten — a `disk_conflict` flag renders a crisp `theme.warning` banner at the top of the editor pane: `File changed on disk` with clickable `[Reload from Disk]`, `[Compare Diff]` (unified diff against disk), and `[Keep Local]` actions.
- **Large-File 120 FPS guard** (`crates/meow-core/src/large_file.rs`): pure classifier flags `LargeFileMode` when `byte_len > 2 MB`, `line_count > 50k`, or any sampled line exceeds 10k chars (minified bundles). Heavy per-frame extras (word-occurrence scans, minimap density, sticky scroll, FIM) are bypassed while rope scrolling/editing/basic search stay snappy; a compact `LARGE` badge shows in the status bar.
- **Opt-In Performance HUD** (`crates/meow-ui/src/perf_hud/`): `View: Toggle Performance HUD` command (default off) renders a crisp floating top-right telemetry strip with rolling FPS, frame time (ms), open buffer count, and active LSP count using `theme.*` tokens.

### Added — Wave 21: Re-Capture v0.2.0 Media Suite with Waves 17–20 & Showcase Refresh
- **Refreshed v0.2.0 media** (`scripts/record_v020_media.py`): re-captured all `v0.2.0` screenshots + videos against the Wave 17–20 binary (responsive layout, column rulers, inlay hints, runner + Performance HUD) using isolated `XDG_CONFIG_HOME` / `XDG_STATE_HOME` (real keys and sessions never touched).
- **7 new Wave 17–20 screenshots** (`docs/screenshots/`): `52_responsive_compact_half_tile.png` (960×1080), `53_responsive_quarter_tile.png` (960×540), `54_multi_tab_runner_perf_hud.png`, `55_inlay_hints_and_rulers.png`, `56_recent_projects_and_todos.png`, `57_scratchpad_json_pretty.png`, `58_system_health_modal.png`.
- **New `v020_06_responsive_and_pro_tools`** (~14s) silent 1080p MP4 + paired GIF (`≤ 4 MB`) showcasing Wave 17–20: Multi-Tab Runner + Performance HUD → `Ctrl+R` Recent Projects + `TODOs` drawer → `Ctrl+Alt+N` Scratchpad + Pretty JSON → `Help: System Health & Diagnostics` modal.
- **Rebuilt `v020_05_full_tour_highlight`** (~40s) reel incorporating the cleanest highlights from clips 01–04 and 06.
- **`docs/SHOWCASE.md`**: added all new `52_`–`58_` screenshots and `v020_06` video/GIF with exact paths, resolutions, durations, file sizes, and captions.
- **README**: feature gallery now embeds `v020_06` (Responsive Layouts & Pro Tools) and updates `v020_05` to ~40s.

## [1.3.1] - Audit & Hardening

### Security

- **Luna slash commands**: Strip leading `/` before parsing so `/clear`, `/diff`, `/review`, `/test`, `/explain` no longer all hit "Unknown slash command"; split on any whitespace. Removed unreadable dummy "Diff" context pill from `/diff`.
- **Luna context pill × panic**: `cx.stop_propagation()` on pill `×` removal so it doesn't bubble to the pin-toggle handler; guard pill index with `get_mut(i)` to prevent out-of-bounds after sibling removal.
- **Luna composer key casing**: Lowercase GPUI key checks (`"up"`/`"down"`/`"enter"`) so Prompt History and Ctrl+Enter diff-accept work; mention-picker check moved above prompt-history navigation.
- **Luna `@file` mention picker**: `collect_files` now takes workspace `root` for correct relative paths; skips `.git`, `target`, `node_modules`.
- **Luna Open Diff in Tab**: `create_dir_all(".meow")` before writing the scratch diff file.
- **GPUI keystroke casing**: All overlay pickers, runner, save-as, git sidebar, grep-replace, dialog keys, and rename dialog now use lowercase key names (`"escape"`, `"enter"`, `"backspace"`) matching GPUI's actual emissions.
- **Modal key leaks**: Pickers/dialogs always `return` (never fall through to VimEngine); recent_picker wired; F1 guarded from hijacking active text-input modals; explorer prompt returns `true`.
- **Filtered navigation**: Snippet/branch/recent pickers clamp selection against `matches.len()` (filtered) instead of the unfiltered list length.
- **UTF-8 safety**: `word_at_cursor` maps char↔byte offsets via `char_indices()`; `find_visible_occurrences` checks boundaries with `chars().next_back()/next()`; `text_transforms` uses `chars[..]` slicing; `comments` `leading_ws` returns a byte offset. Regression tests for `caféLatte`, `é_foo`, NBSP.
- **Snippets**: Removed stray `}` from Python snippets; `#` → `//` in Go snippets; unique temp dir names in tests.
- **CLI**: `meow file:42` now jumps to line 42, col 0 (was requiring both line and col).
- **Brackets**: Strip trailing `//` comments before backward scanning; `skip_string_backward` counts consecutive `\` so `\"` doesn't terminate early.
- **Breadcrumbs**: `max_lines == 0` guard in `extract_symbol_slice`; heading requires whitespace after `#`.
- **Indent**: Clamp `target.width()` to `>= 1`.
- **Line ops**: Bounds guard in `duplicate_lines`/`sort_lines`.
- **Git branches**: Filter out `(HEAD detached ...)` entries.
- **Symbols**: Handle `pub(in crate::foo)` by scanning to matching `)`.

### Changed

- **Outline sidebar**: Fixed width uses `SIDEBAR_W` (no longer pushes canvas off-screen); interactive filter with focus state; `justify_end` for line numbers; `window.focus()` after jump; filter header visible when empty.
- **Word occurrence highlights**: Wired through `CanvasProps` → `EditorCanvas::paint` → `paint_word_occurrences`; `show_word_occurrences` toggle via palette command.
- **Zen Mode**: Hides status bar row (incl. RAIL_W spacer); `outline_open` included in `ZenSnapshot`.
- **Breadcrumbs**: Renamed `BREADCRUNBS_BAR_H` → `BREADCRUMBS_BAR_H`; shared `breadcrumb_height()` helper.
- **Status bar**: Avoids double separator when a status message is present.
- **Light themes**: Replaced hardcoded dark hex literals with `theme.*` tokens in home screen rows, PDF preview, palette keycaps, and folder icons.
- **detect_line_ending**: Uses `str::matches` instead of `str::lines` so CRLF files are correctly detected.
- **Gemini provider**: URL now includes `?alt=sse&key=` for real SSE frames; unique tool-call IDs (`gemini-{idx}-{part_idx}`).
- **OpenAI/NVIDIA provider**: Tool results no longer duplicated in the request body.
- **Anthropic provider**: Captures `input_tokens` from `message_start.message.usage`; computes `total = prompt + completion`; flushes unclosed `tool_use` blocks on EOF.
- **Usage accumulation**: Replaces (not adds) cumulative per-chunk usage from Gemini.
- **Agent loop**: Does not emit `LoopEvent::Done` after `LoopEvent::Error`.
- **Verification policy**: `run_verification` gates through `validate_verification_command`; sets `.current_dir()` to workspace root. Policy rejects shell metacharacters (`\n`, `\r`, `$`, `>`, `<`, `(`, `)`, `` ` ``), forbidden substrings (`--ext-diff`, `-exec`), blocked pairs (`cargo run`, `cargo install`, `python3 -m pip/http.server/pdb`), and allows only explicit (program, subcommand) pairs.
- **SessionStore**: `session_path` rejects empty IDs and IDs containing `/`, `\`, `..`, or `\0` (path traversal). `save` redacts title, plan graph, and decision log in addition to messages.
- **Redaction**: Expanded to cover `Authorization: Bearer <token>`, PEM private key blocks, `.env`-style assignments (`API_KEY=`, etc.), and JWTs (`eyJ...`). Wired across slash commands, context pills, session export, and session store persistence.
- **CI**: LOC audit excludes the `total` line; release matrix uses explicit `include:` combinations (no broken Cartesian product); `--offline` dropped from cargo build; release job separated from build job.
- **Packaging**: AUR PKGBUILD URL points to `SachinyadavAug20/Meow`; `--offline` replaced with `cargo fetch --locked` in `prepare()`; removed non-existent `meow.svg` install line.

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

### Added — Wave 13: Sticky Scroll, Word-Level Split Diff + Per-Hunk AI Review & FIM Ghost Completions
- **Sticky Scroll canvas**: enclosing scope headers pinned at the top of the editor canvas when scrolled past a declaration (`settings_sticky_scroll`), sharp `0px`-corner strip with right-aligned line numbers matching the gutter, `theme.bg_elevated`/`theme.border` styling, hover highlight, click-to-jump to the scope declaration, and zero off-by-N click drift via `sticky_header_h` subtracted from canvas hit-test Y.
- **Word-Level Split Diff**: `Unified | Split` toggle in Source Control diff views; paired `-`/`+` lines aligned side-by-side with a crisp `1px` divider and intra-line word-level tints (`theme.diff_add_bg`/`theme.diff_del_bg`) via the pure `diff::split` row aligner.
- **Per-Hunk AI Review**: `Accept Hunk` / `Reject Hunk` on individual `PendingDiff` hunks (in addition to `Accept All` / `Reject All`), with atomic undo history via the pure `apply_hunk` applicator.
- **Opt-In FIM Ghost Completions**: fill-in-the-middle inline ghost text rendered muted italic after the cursor in Insert mode; `Tab` accepts the full suggestion, `Ctrl+Right` accepts the next word, `Esc` dismisses. Opt-in (`fim_enabled = false`), gated by `policy.toml` (`disable_ai`, `allowed_providers`, `force_local_only`), `ContextShield` (`.env*`, `*.pem`, `*.key`, `*secret*`, `.meowignore`), and `redact_secrets` on prefix/suffix before any outbound call.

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
