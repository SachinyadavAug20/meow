# meow CHANGELOG

All notable changes to meow are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/), and this
project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased] - Corporate-Grade Visual System & Production Hardening

### Added
- **Corporate theme pair** (`meow-corporate-dark`, `meow-corporate-light`): neutral slate/graphite surfaces with a calm slate-blue accent, high-contrast WCAG AA text, sharp 0px grid, and crisp 1px structural dividers. `meow-corporate-dark` is now the signature default theme.
- **Home Screen quick actions**: added Settings and Keyboard Shortcuts chips alongside Open Folder / New File, plus a Version & Docs footer.
- **Atomic config writes**: `meow_engine::config::write_config` now writes to a temp sibling and renames, so a crash never leaves a partially-written config.

### Added — Wave 7: Session Restore, Project Search & Replace, Document Outline & Code Folding
- **Session Restore**: crash-safe workspace sessions stored under the XDG state dir (`$XDG_STATE_HOME/meow/sessions/<workspace_hash>.json`, never inside the project folder) via atomic temp-sibling write + rename. Restores ordered open tabs, active tab index, per-buffer cursor/scroll clamped to buffer bounds, split ratio, sidebar width/open state, and bottom drawer height/open state; missing files are skipped gracefully. Auto-saved on clean exit and tab/layout changes.
- **Project Search & Replace**: pure engine planner (`Ctrl+Shift+F`/`Ctrl+Shift+H`) with match case, whole word, regex (invalid regex returns a structured error — zero panics), include/exclude globs, `.gitignore` awareness, binary skipping, a dry-run planner reporting `N replacements across M files`, atomic per-file writes, `Replace in File`/`Replace All` gated by a `0px`-corner confirmation modal, and open-buffer sync after replacement.
- **Document Outline**: pure-Rust fallback symbol extractor (Rust `fn`/`struct`/`enum`/`trait`/`impl`/`mod`, JS/TS `function`/`class`/`interface`/`type`, Python `def`/`class`, C/C++, Go, Markdown headings) with `enclosing_symbol` resolution; Outline sidebar panel with kind badges, filter input, active-symbol highlight, and single-click jump; enclosing symbol appended to the breadcrumbs bar.
- **Code Folding & Word Wrap**: foldable brace/indentation ranges with `FoldState` (`toggle_fold`/`fold_all`/`unfold_all`, zero panics), Vim `za`/`zM`/`zR` keys, Command Palette fold entries, gutter chevrons, and `View: Toggle Word Wrap` (`Alt+Z`).

### Fixed
- **Hardcoded color audit**: migrated remaining UI chrome colors onto `theme.*` tokens; zero hardcoded hex colors remain in meow-ui chrome code.

### Added — Wave 9: Enterprise BYOK Configuration & Smart AI Workflows
- **BYOK Control Center**: dedicated `AI & BYOK` section in Settings plus the Luna dock settings panel — provider selector (NVIDIA NIM, OpenAI, Anthropic, Google Gemini, Ollama, Custom OpenAI-Compatible), editable endpoint + model ID, secure API key entry with Show/Hide toggle and Clear, masked-key display (`sk-…1234`, never the full key), env-var fallback badge (`Using env: OPENAI_API_KEY`), and a non-blocking "Test Connection" reporting status + latency.
- **Secure key storage**: BYOK keys persisted only to user-private XDG config (`~/.config/meow/luna.toml`) via atomic temp-sibling write + rename with `0600` Unix permissions — never in `.meow/`, never logged or shown raw.
- **Local-Only Mode**: toggle that enforces at the provider/client boundary that only loopback hosts (`localhost`, `127.0.0.1`, `::1`) are reachable, blocking remote outbound requests with a clear message before any network call.
- **Smart AI Actions**: `AI: Explain Selection`, `AI: Refactor Selection`, `AI: Fix Diagnostics at Cursor`, and `AI: Generate Unit Tests` — bounded, UTF-8-safe prompts built from selection/diagnostics and reviewed via `PendingDiff` (Accept / Reject / Undo).
- **AI Commit Message**: "Draft with Luna" in the Source Control panel reads the staged `git diff` and builds a conventional-commit prompt (`<type>: <subject>`, `<= 72` char subject) via `commit_message_prompt`.
- **Context chips & telemetry footer**: removable context chips above the AI composer showing exactly what will be sent (`File:`, `Selection:`, `Diagnostics:`, `Symbol:`), plus a dock footer strip with provider/model, `LOCAL ONLY` lock badge, and session token count.
- **Calm AI empty state**: replaced the harsh "API key not configured" banner with a calm empty state and a single "Configure BYOK Provider" action button.

### Added — Wave 10: AI Differentiation & Reliability Hardening
- **Outbound Secret Redaction + `.meowignore` Shield**: secrets (OpenAI `sk-...`, AWS `AKIA...`, GitHub `ghp_`/`github_pat_...`, Bearer tokens, JWTs, PEM private keys) are redacted to `[REDACTED_SECRET]` from outbound AI payloads inside `start_turn` before any provider call, with a `N secrets redacted` warning badge in the dock footer. Sensitive files (`.env`, `*.pem`, `*.key`, `id_rsa`, `credentials.json`, `*secret*`, plus user `.meowignore` patterns) are blocked from AI context attachment with a "Blocked by AI Context Shield" notice. Nothing is auto-created in `.meow/`; only what already exists is read.
- **Inline `Ctrl+K` AI Edit + Slash Prompt Library**: `Ctrl+K` opens a sharp floating edit bar with a slash-prompt picker (built-ins `/review`, `/security`, `/refactor`, `/tests`, `/docs` plus team-custom `.meow/prompts/*.md`) that inserts rendered prompts into the instruction and dispatches through Luna for atomic `PendingDiff` accept/reject review.
- **Quick Model Switcher**: the dock footer provider/model badge is clickable and cycles among configured BYOK profiles, persisting the selection to `~/.config/meow/luna.toml`.
- **Zero-Content Usage Ledger**: one JSONL record per completed turn appended to `~/.local/state/meow/ai_usage.jsonl` (`0600` perms) with only `timestamp_utc`, `provider`, `model`, `local_only`, `prompt_tokens`, `completion_tokens`, `latency_ms`, `secrets_redacted` — never prompt text, files, or keys. `AI: Copy Usage Summary` aggregates turns, tokens by provider/model, and total secrets redacted.

### Added — Wave 8: Project Search & Replace UI, Multi-Cursor UX & Panel Consistency
- **Project Search & Replace UI**: wired `crates/meow-engine/src/project_search/` into the Search sidebar (`Ctrl+Shift+F` / `Ctrl+Shift+H`) under `meow-ui/src/project_search_ui/` with match case / whole word / regex toggles (invalid regex shows a `theme.error` inline error — zero panics), include/exclude glob inputs, collapsible per-file result groups with match-count badges, line numbers, UTF-8-safe highlighted match spans, and single-click jump to `(file, line, col)`; `Replace in File` / `Replace All` run through a dry-run planner into a crisp `0px`-corner confirmation modal (`Replace N occurrences across M files?`), execute atomic per-file writes, reload open buffers, and surface a toast summary.
- **Multi-Cursor UX**: `Ctrl+D` (add next occurrence), `Ctrl+Shift+L` (select all occurrences), and `Alt+Click` (toggle cursor at clicked position) in the engine with UTF-8-safe word boundaries and overlap deduplication; secondary cursors render as dimmed blocks on the canvas and the status bar shows `[N cursors]` when multi-cursor is active; `Esc` collapses to the single primary cursor.
- **Empty-state & FocusStack sweep**: uniform corporate single-line empty states for Explorer / Project Search / Source Control / Problems / Command Runner / Outline using `theme.text_muted`; every modal (Settings, Keybindings, Theme Picker, Command Palette, Tab Context Menu, Explorer Context Menu, Explorer Delete, Git Discard, Project Replace, Find/Replace) dismisses cleanly on `Esc` and restores focus to the editor canvas.

### Added — Wave 2: Workbench, Tabs, Canvas & Status Bar UX parity
- **Draggable bottom drawer & sidebar resizers**: `1px` visual / `4px` hit-target sashes on the bottom drawer top edge and the left sidebar right edge, clamped to `[BOTTOM_DRAWER_MIN_H, BOTTOM_DRAWER_MAX_H]` and `[180, 480]`, highlighting to `theme.accent` while dragged. Keyboard toggles: `Ctrl+J` (bottom drawer) and `Ctrl+B` (sidebar).
- **Breadcrumbs bar clickable parents**: parent directory segments in the breadcrumbs strip are now clickable (copy the cumulative path to the clipboard + status toast).
- **Smart tab bar**: duplicate-basename disambiguation (shortest unique dimmed parent path, e.g. `mod.rs  meow-ui/src/`), dirty dot → close `×` on hover, middle-click to close, and pinned tabs sorted to the left with a pin indicator.
- **Tab disambiguation helper**: pure, unit-tested `tab_disambiguation::disambiguate` for computing the shortest unique parent path of duplicate basenames.

### Added — Wave 3: LOC Cleanup, Tab Context Menu, Overview Ruler, Fuzzy Highlight & Find/Replace Polish
- **Tab right-click context menu**: Close / Close Others / Close to the Right / Close Saved / Pin-Unpin / Split Right / Copy Relative Path / Reveal in Explorer, rendered as a crisp `0px`-corner `1px`-bordered floating menu anchored at the cursor and dismissed on click-outside or `Esc`. Pure tab-closing/sorting index logic is unit-tested.

### Added — Wave 4: Explorer, Source Control, Runner & LSP/Problems Polish
- **File Explorer**: header toolbar (New File / New Folder / Collapse All / Reveal Active File / Refresh), inline live tree filter with clear button and `Esc`-to-clear, right-click context menu, pure filename validation (unit-tested), Git status decorations with dirty-folder propagation.
- **Source Control**: commit subject live character counter (`> 72` highlighted with `theme.warning`), Staged / Changes sections with Stage / Unstage / Discard / Open File hover actions, click-to-jump unified Diff views.
- **Command Runner**: `file:line[:col]` output link parser (unit-tested) rendering clickable diagnostic links that jump to file, line, and column; Run / Re-run / Stop / Clear toolbar with exit-code + elapsed-time status badge.

### Added — Wave 5: Interactive Wiring, LSP/Problems Polish, Shortcuts, Live Theme Preview & Zen Mode
- **Command Runner clickable diagnostics**: `file:line[:col]` matches in runner output render as underlined accent-colored clickable spans that open the target file at `(line, col)`.
- **Command Runner status badge**: crisp exit-code + elapsed-time badge (`Running…`, `Exit 0`, `Exit N`) in the drawer header.
- **Overview ruler vertical scrollbar**: thin `2px` tick marks inside the scrollbar track for LSP errors (`theme.error`), warnings (`theme.warning`), find matches (`theme.accent`), and the cursor line, plus a draggable thumb; pure line-to-ratio mapping is unit-tested for `0`, `1`, and `100_000+` lines.
- **Fuzzy match substring highlighting**: UTF-8 char-boundary-safe span splitting for command palette / quick-open rows, with category prefixes (`File:`, `View:`, `Git:`, `LSP:`, `Theme:`) and right-aligned keybinding hints; supports `:line[:col]` quick jump.
- **Find & Replace polish**: `Ctrl+F`/`Ctrl+H` floating bar with match-case/whole-word/regex toggles, live `N of M` counter, Prev/Next/Replace/Replace All, `Esc` returns focus to canvas; invalid regex never panics (error border + inline indicator). Whole-word search added to `FindReplaceState`.
- **Status bar**: clickable Errors/Warnings counter toggles the Problems drawer; `(N selected)` shown next to `Ln X, Col Y` when a selection is active, alongside indentation, encoding (`UTF-8`), and line ending (`LF`/`CRLF`).

### Added — Wave 4: Explorer, Source Control, Runner & LSP/Problems Polish
- **File Explorer**: full daily-driver workspace tree with header toolbar (New File / New Folder / Collapse All / Reveal Active File / Refresh), inline live tree filter with `×` clear and `Esc`-to-clear, right-click context menu (Open / Open to Side / New File / New Folder / Rename / Delete / Copy Path / Copy Relative Path), pure filename validation (unit-tested), and Git status decorations (`M`/`U`/`A`/`D`) with dirty-folder propagation to parent folders.
- **Source Control**: commit subject live character counter highlighting `> 72` chars (`theme.warning`), distinct Staged / Changes sections with per-file Stage/Unstage/Discard/Open hover actions, and click-to-jump unified Diff views using semantic `theme.diff_*` tokens with line numbers and hunk headers.
- **Command Runner**: toolbar with Run / Re-run / Stop / Clear and a status badge (`Running…` / `Exit 0` / `Exit N` with elapsed duration); pure, unit-tested `file:line[:col]` output link parser so clicking a compiler diagnostic jumps to that file, line, and column.
- **LSP & Problems**: completion rows with crisp kind badges (`fn`, `struct`, `var`, `kw`, `mod`) and matched-prefix highlighting; viewport-clamped hover cards with signature header + body; Problems drawer with severity (`All`/`Errors`/`Warnings`/`Info`) and text filters, diagnostics grouped by file with `line:col` and source badges, click-to-jump, and a `No problems detected in workspace` empty state.

## [9.0.0] - Release Polish, Headless README Sync & Demo Pipeline

### Added
- **Headless Demo Video Pipeline** (`scripts/record_demo_headless.py`): silent, dark minimalist 1080p H.264 showcase (~60s, `lanczos` scaling + subtle 0.25s crossfades) recorded via isolated Hyprland `meow-qa` headless output with zero popups on the user's display.
- **README & Screenshot Sync**: expanded `SCREENSHOT_SYNC_MAP` and synced all 31 Dark/Light screenshots (`30_split_editor`, `31_problems_drawer`, `33_git_panel`, `37_luna_chat_trace`, `38_luna_mention`, `39_luna_skills`, LSP hover/rename, etc.).

### Fixed
- **Markdown Preview initial frame (`11_markdown_preview`)**: deferred offscreen raster PNG decodes below the fold (`block_index > 14` until scroll) so opening `README.md` renders full-resolution non-blocking frames immediately without stalling Wayland resize.
- **LSP Hover vertical offset (`17_lsp_hover`)**: anchored hover popups cleanly below the cursor line (`cursor_y + cell_h + SPACE_SM`), flipping above only near the bottom edge so the cursor line remains unobstructed.
- **Headless capture reliability**: post-map QA repaint pulses and true per-channel spread detection in `_region_stats` (`scripts/visual_qa.py`) eliminate black/half-frame headless captures and avoid spurious reload toasts.

## [8.0.0] - 120 FPS Frame-Budget Polish & All-6-Crates Hardening

### Added
- **Zero-blocking UI thread audit**: moved synchronous filesystem/git work off `render()`/`paint()`/`on_key_down()`, stabilized `ShapedLineCache`/`SyntaxCache`/`MinimapCache`, and bounded word-occurrence + diagnostic lookups to visible rows (`O(screen_rows)`).
- **Hyprland Lua Headless Isolation**: `hyprctl output create headless meow-qa` + `hyprctl eval hl.*` rules keep QA captures offscreen with zero focus steal.

### Fixed
- **1,199/1,199 workspace tests** (including `109/109` `nvim_oracle` parity) passing across all 6 crates with `<= 300 LOC` cap per `.rs` file.

## [7.0.0] - Unified FocusStack, Toast Stack, Split/Git/Modal Fixes & LSP Hardening

### Added
- **Unified `FocusStack` / `UiLayer` state machine** (`crates/meow-ui/src/focus_stack.rs`): single source of truth for keyboard dispatch, deterministic `Esc` pop, 2px active-pane bar, solid vs. 1px hollow editor cursor, and status-bar active-layer pill.
- **Bottom-right Toast Stack** (`crates/meow-ui/src/toast.rs`): non-blocking `Info`/`Success`/`Warning`/`Error` toasts with 2px semantic stripe and 4s auto-expire.
- **Live LSP status indicator** (`LSP · <server>` / `starting…` / `off`) and clickable `E:N W:N` Problems toggle in the status bar.

### Fixed
- Restored real interactive secondary pane in split editor (`view_split.rs`).
- Fixed Source Control sidebar `"Loading..."` hang and commit button contrast (`git_sidebar/`).
- Fixed modal `0` symbols off-by-one badge, upper-center sheet positioning, and selected-row WCAG contrast across Dark and Light themes.
- Fixed Light-theme Luna composer bottom-pinning (`dock_stream.rs`) and `e2e_lsp_full_lifecycle` deterministic stdio flushing (`meow-lsp`).

## [Unreleased]

### Added

- **Breadcrumbs bar**: compact 22px path + enclosing-symbol strip beneath the tab bar (`dir › subdir › file.rs › [fn] symbol_name`). Clicking the filename copies the workspace-relative path; clicking the symbol opens Go-to-Symbol. Hidden in Zen Mode and on the Home Screen. Toggle via "View: Toggle Breadcrumbs" in the Command Palette. Default enabled. (`breadcrumbs_bar.rs`, `meow_core::breadcrumbs`)
- **Pure-Rust bracket matcher** (`meow_core::brackets`): `find_matching_bracket` / `find_adjacent_bracket_match` with `()` `[]` `{}` recognition, string/comment skipping, 2000-line scan cap. `%` motion wired to the Vim engine; active-pair highlight painted on the editor canvas (`canvas_brackets.rs`).
- **Indentation detection & conversion** (`meow_core::indent_detection`): `detect_indent` (Spaces/Tabs with width, GCD-based width estimation), `convert_indentation` (bidirectional Spaces↔Tabs), `status_label`. Status-bar indentation cell (`Spaces: 4` / `Tabs: 4`) that cycles on click. Palette commands: "Edit: Convert Indentation to Spaces (4/2)", "Edit: Convert Indentation to Tabs".
- **Column ruler** (`Alt+R`): cycles `None → 80 → 100 → 120 → None`, drawn as a crisp 1px vertical guide in the editor canvas.
- **Luna +Sym context pill**: attaches the enclosing symbol at the cursor (name + line range + source snippet capped at 160 lines) as a `Sym` context pill. Falls back gracefully with "No enclosing symbol at cursor" status when no symbol is found.
- **Luna `/explain` slash command**: attaches the current selection or enclosing symbol and asks Luna for a concise technical explanation.
- **Luna composer prompt history** (`meow_core::prompt_history`): Up/Down navigate up to 50 recent non-empty prompts with consecutive deduplication, draft preservation on first Up, and draft restore when Down runs past the newest entry.
- **Smart o / O auto-indentation** (`view_smart_indent.rs`): copies the previous line's leading whitespace and adds one indent level when the line ends with an opener (`{`, `:`, `(`, `[`), preserving 109/109 nvim_oracle parity.
- **Go-to-Line** (`Ctrl+G` / `Alt+G`): opens a clean, empty Go-to-Line modal (`overlays_goto_line.rs`) instead of prefiling the FilePicker with `:`.
- **Live : Ex-command suggestion engine** (`ex_suggestions.rs`, `overlays_ex_suggest.rs`): prefix/substring scoring with Up/Down/Tab navigation for live Ex commands.
- **which-key pending-chord popup** (`which_key.rs`, `overlays_which_key.rs`): shows pending chord suggestions for `<Space>`, `g`, `gr`, `z`, `Z`, `[`, `]`, `gc`, text objects, marks, registers, and macros.

### Changed

- `view_input_extra.rs` LOC debt cleared: extracted `view_input_shortcuts.rs`, `view_input_shortcuts_nav.rs` (all global chord handlers), reducing the file from 301 to 38 LOC.
- `view_palette_actions.rs` reduced by extracting `view_palette_actions_view.rs` (view/config/help command handlers).
- Canvas text-row painting extracted to `canvas_painting::paint_text_rows`.
- `brackets`, `breadcrumbs`, `indent_detection` tests moved to integration test files to keep source modules under the 300 LOC cap.

### Fixed

- **Global mouse click/drag offset** via the painted `CanvasHitBox` (`Rc<Cell<...>>`), plus an 8px gutter breathing gap synced with hit-testing so the Normal-mode block cursor never crowds the gutter divider.
- **Stuck completion popup** (active buffer instead of Buffer #0, prose auto-trigger disabled) and `start_col` duplication on accept.
- **Wayland/Hyprland punctuation key mappings** (`;`, `,`, `.`, etc.) and `<lt>` / multi-byte UTF-8 character handling (`.chars().count() == 1` instead of `.len() == 1`).
- **Theme-unified syntax colors** across editor, minimap, and Markdown code blocks (`theme.syntax_color(kind)`); C/C++ token priority (types > keywords, `std::` qualifiers, multi-char operators, preprocessor directives).
- **Dirty indicator cleared on clean disk reload**; stale status bar messages cleared on tab switch.
- **Explorer New file: prompt Ctrl+W/Ctrl+T modifier hijack**: `explorer_prompt_consumes_key()` rejects Ctrl/Alt chords so they route to global chords (e.g. closing a scratch tab); prompt auto-dismisses on tab switch and canvas click; pinned placement below the PROJECT header with focus stripe, hint, and × button; `vim.mode = Mode::FileExplorer` sync when opening the prompt.
- **Root container `.size_full().min_w_0().overflow_hidden().bg(theme.bg_editor)`** so Wayland/Hyprland tiling resizes never reveal unpainted grey margins.
- **Hover-to-close on dirty tabs** (18×18 fixed slot, zero layout shift) and **hover tooltips + status feedback** on explorer header buttons.
- **Outline panel** (`Alt+O`), **word occurrence highlight**, **text transforms**, **Go-to-Line** (`Ctrl+G` / `Alt+G`), **Luna `/diff`**, and **+Sym context pill** organized from prior [Unreleased] entries.
- **Security & reliability audit fixes** (V4.3A/B: UTF-8 panics, slash commands, LLM streaming SSE/token accounting, policy gates, session path traversal, secret redaction).

### Fixed (V5.2)

- **Panic-path hardening**: Replaced byte/char-index mismatches in `redaction_patterns.rs` (`find()` byte index used as `chars().nth()` char index) and `local_complete.rs` (char index compared to byte length and used as byte slice) — both panicked on multi-byte UTF-8 input. Added regression tests.
- **Large-file smoothness guards**: `MAX_HIGHLIGHT_LINE_LEN = 10_000` cap in syntax highlighting (lines beyond render as plain text); `MAX_WORD_LINE_LEN = 10_000` cap in `word_at_cursor` (returns `None` beyond cap). Extracted `find_visible_occurrences` to `word_occurrence_scanner.rs` and `current_token` to `current_token.rs` to stay under LOC cap.
- **LSP resilience**: `ServerExited` event emitted when an LSP server process dies (stdout EOF), so the UI clears stale diagnostics/completion state. Completion responses for closed/stale buffers are ignored. Completion popup dismissed on buffer close (`close_buffer` / `close_buffer_at`).

### Fixed (V5.3)

- **UTF-8 byte/char sweep**: `match_glob_str` (Luna agent scope + glob skill) now uses `chars()` / `len_utf8()` instead of `split_at(1)` / byte slicing, eliminating panics on multi-byte UTF-8 glob patterns and target strings (`café`, `→`, `₹`, emoji). Extracted to `glob_matching.rs` with regression tests.
- **Atomic session writes**: Workspace session (`.meow/session.json`) and Luna sessions (`.meow/sessions/*.json`) already use temp-file + rename; corrupt/truncated JSON on startup falls back gracefully (no panic).
- **Explorer filesystem guards**: `prompt_confirm` rejects path traversal (`..` segments) and NUL bytes (`\0`) in New file / Rename names, and rejects empty/whitespace-only names. Regression tests in `explorer_tests.rs`.

### Added — Wave 6: Final Interactive Polish (Explorer CRUD, Problems Filters, LSP Popups & Git Diff/Discard)
- **Explorer live inline create/rename**: `a`/`A` (new file/folder) and `r` (rename) open a live-validated inline input row in the header, validated against `explorer_validate` (empty, separators, `.`/`..`, NUL, reserved DOS names, sibling collisions) with a `theme.error` border + reason; `Enter` is blocked until valid, `Esc` cancels. New files open in the active pane on confirm.
- **Explorer safe-delete modal**: `d` (key or context menu) opens a crisp `0px`-corner, `1px`-bordered FocusStack confirmation naming the exact file/folder, with `Cancel` (default) and `Delete` (`theme.error` accent). Uses `delete_explorer_entry` so I/O errors surface via toast instead of panicking; tree refreshes and toasts on success.
- **Problems drawer filters**: severity toggles (`All` / `Errors` / `Warnings` / `Info`) with live counts plus a compact text substring filter (path, message, code), all pure and unit-tested (`filter_diagnostics`, `group_by_file`, `counts_by_severity`). Click-to-jump and the compact `No problems detected in workspace` empty state preserved.
- **Source Control discard confirmation**: clicking `↺` on an unstaged change opens a FocusStack confirmation before `git restore`, never discarding silently.
- **Unified diff click-through**: clicking any modified file in Staged/Changes opens a read-only unified diff with line numbers, hunk headers, and `theme.diff_*` add/del tints.
- **LSP completion popup polish**: crisp kind badges (`fn`/`struct`/`var`/`kw`/`mod`/`type`), UTF-8-safe matched-prefix highlight, right-aligned type/detail, and a pure viewport clamp so the popup never overflows right or bottom edges.
- **LSP hover card polish**: crisp `0px`-corner, `1px`-bordered scrollable popup with a signature header, `1px` divider, and clean body, clamped inside viewport bounds via the same pure clamp helper.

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
