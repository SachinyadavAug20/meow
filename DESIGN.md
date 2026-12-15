# meow — Design System

Classic, ultra-minimal editor UI in the spirit of Zed / vim. Every color and
measurement is a named token; nothing is a magic hex literal.

## Intent

- **Human:** a developer editing files, iterating fast, constantly context-
  switching between the canvas and the file tree.
- **Task:** navigate, open, edit, and search files with zero visual noise.
- **Feel:** calm, dense, technical. Like a well-worn notebook — quiet surfaces,
  crisp hairlines, one accent color, type that does the hierarchy work.

## Product domain

Concepts / metaphors from the editor's world:
1. **Buffer** — an open file in a tab.
2. **Gutter** — the line-number column left of the code.
3. **Explorer** — the project file tree sidebar.
4. **Mode** — Normal / Insert / Visual / Command / Explorer / Grep.
5. **Register / mark / jumplist** — vim navigation state.
6. **Canvas** — the text painting area.

## Color world (Tokyo Night dark)

Physical reference: a dark terminal with selective blue/yellow accents — like a
code editor at night. One hue (blue), shifted only in lightness across surfaces.

| Token | Value | Use |
| --- | --- | --- |
| `background` | `0x1a1b26` | canvas surface |
| `sidebar_bg` | `0x16161e` | sidebar surface (slightly darker) |
| `border` | `0x292e42` | 1px hairlines |
| `active_line` | `0x24283b` | cursor-line highlight |
| `gutter_bg` | `0x16161e` | line-number column |
| `gutter_fg` | `0x565f89` | inactive line numbers, separators |
| `gutter_active` | `0xc0caf5` | active line number |
| `foreground` | `0xc0caf5` | body text, selected rows |
| `cursor` | `0x7aa2f7` | accent (active tab bar, selected border) |
| `mode_command` | `0xe0af68` | overlay labels ("Grep >", ":") |

## Sidebar tokens

| Token | Value | Use |
| --- | --- | --- |
| `sidebar_header` | `0x7aa2f7` | uppercased root name |
| `sidebar_border` | `0x292e42` | header bottom hairline |
| `row_folder` | `0x7aa2f7` | folder rows |
| `row_file` | `0xa9b1d6` | file rows |
| `row_active` | `0xc0caf5` | currently open file (bold) |
| `row_selected_bg` | `0x24283b` | selected row background |
| `row_selected_accent` | `0x7aa2f7` | selected row left bar |
| `row_empty` | `0x565f89` | "(empty folder)" |
| `prompt_label` | `0xc0caf5` | "New file:"/"Rename:"/"Delete? (y/n)" |
| `prompt_input` | `0x7aa2f7` | prompt text |

## Tab bar tokens (32px)

| Token | Value | Use |
| --- | --- | --- |
| `tab_active_text` | `0xc0caf5` | active tab label |
| `tab_inactive_text` | `0x565f89` | inactive tab label |
| `tab_dirty` | `0xe0af68` | dirty dot |

## Depth strategy: borders-only (clean, technical, dense)

No drop shadows. Surfaces are separated by `1px` `border` hairlines and subtle
surface lightness shifts (`sidebar_bg` slightly darker than `background`). The
active tab gets a `2px` `cursor` accent bar on bottom; the selected explorer
row gets a `2px` `cursor` accent bar on the left.

## Typography

- **Family:** `FiraCode Nerd Font` for code; system UI font elsewhere.
- **Size scale:** body `text_sm` (~13px), headings/labels `text_xs` (~11px,
  tracked), line numbers `text_xs`.
- **Hierarchy:** weight + color, not size. Active line number `gutter_active`
  bold; inactive `gutter_fg`. Selected row bold white. Active file row bold.
- **Tracking:** headings slightly tight; body near zero.
- **Line height:** comfortable (~1.5) for body.

## Spacing

4px/8px grid:
- Sidebar rows: `px(10)` horizontal, `py(3)` vertical, depth padding
  `px(10 + depth * 14)`.
- Gutter hairline: `1px` `border`.
- Tab bar: `32px` tall, `px(14)` tab padding, `px(6)` dirty dot margin.
- Status bar: `26px`, `px(10)` horizontal padding, rounded `px(5)` mode pill.

## Design System Tokens (`crates/meow-ui/src/tokens.rs`)

Single source of truth for all layout & spacing constants. Zero magic pixel
numbers are scattered across components.

| Category | Token | Value | Use |
|----------|-------|-------|-----|
| Spacing | `SPACE_XS` | 4px | keycap gaps, micro spacing |
| Spacing | `SPACE_SM` | 6px | tight component gaps |
| Spacing | `SPACE_MD` | 8px | base component padding |
| Spacing | `SPACE_LG` | 12px | section padding, modal px |
| Spacing | `SPACE_XL` | 16px | major section gaps |
| Spacing | `SPACE_2XL` | 24px | outer breathing room |
| Radius | `RADIUS_SM` | 4px | keycaps / pills |
| Radius | `RADIUS_MD` | 6px | rows / buttons |
| Radius | `RADIUS_LG` | 10px | panels |
| Radius | `RADIUS_XL` | 12px | modals |
| Chrome | `RAIL_W` | 44px | activity rail width |
| Chrome | `SIDEBAR_W` | 244px | explorer sidebar width |
| Chrome | `TAB_BAR_H` | 36px | tab bar height |
| Chrome | `BREADCRUMB_H` | 26px | breadcrumb bar height |
| Chrome | `STATUS_BAR_H` | 28px | status bar height |
| Chrome | `MODAL_ROW_H` | 32px | modal row height |
| Chrome | `MODAL_FOOTER_H` | 30px | modal footer height |

All values are multiples of 2px and follow a 4px base grid. `SPACE_SM = 6px`
is used for tight control zones; `SPACE_2XL = 24px` for major areas.

## Unified Modal Shell (`crates/meow-ui/src/modal_shell.rs`)

All four modals (Fuzzy Finder, Live Grep, Theme Picker, Command Palette)
share one consistent floating modal chrome:

- **Backdrop:** dimmed scrim (`rgba(0,0,0,0.55)`), absolute, full-window,
  centered flex container. Clicking the scrim closes the modal.
- **Card:** `rounded(12px)`, `bg(bg_panel)`, crisp `1px` `border(border_active)`,
  responsive max width (`min(640px, 85vw)` single-pane / `min(920px, 90vw)`
  split-pane), max height `72vh`.
- **Search Header** (`h(44px)`): leading icon, query text with accent caret
  or muted placeholder, right-aligned muted result-count badge. Bottom
  hairline `border_subtle`.
- **List Rows** (`h(32px)`, `px(12px)`, `rounded(6px)`, `cursor_pointer()`):
  selected row gets `bg(bg_active)` + `2px` left accent bar; hover gets
  `bg(bg_hover)`. Right-aligned monospace shortcut keycap badges.
- **Footer Bar** (`h(30px)`): top hairline `border_subtle`, `bg(bg_panel)`,
  compact keycap hints (`↑↓ navigate · ↵ select · Esc close`). List container
  uses `overflow_hidden()` so rows never overlap the footer.

## Depth Strategy

Borders-only (clean, technical, dense) — no drop shadows. Surfaces are
separated by `1px` `border` hairlines and subtle surface lightness shifts.
The active tab gets a `2px` accent bar on bottom; the selected explorer row
gets a `2px` accent bar on the left; the active gutter line gets a `2px`
accent bar on the left edge.

## XDG Session State & Lazy `.meow/`

### Strict Lazy `.meow/` Creation

Opening a workspace **never** auto-creates `<workspace>/.meow/`. The directory
is created only when the user explicitly runs:
- `:meow init` / `:config local`
- `Ctrl+P → "Config: Init Workspace .meow/"`
- Explicitly saves a workspace-scoped config

The `.meow/` directory is only touched by `write_config()` (config.rs), which
is called exclusively from these explicit user actions. Reading `.meow/ignore`
or `.meow/config.toml` never creates the directory.

### XDG Ephemeral State (`state.toml`)

Personal, non-repo session state lives in
`$XDG_STATE_HOME/meow/state.toml` (default `~/.local/state/meow/state.toml`),
**never** inside `<workspace>/.meow/`:

- `recent_files`: Real MRU list (up to 15 files, deduplicated, pruned if
  deleted on disk). Displayed on the Home Screen `[0]`..`[5]` before falling
  back to workspace root files.
- `last_workspace`: Last workspace root path.

Saved cleanly on file open and clean exit (via `Drop`), never panics on
read-only or missing directories. Unit tests live in
`crates/meow-engine/src/state_store.rs`.

## Component patterns

**Explorer row** (`sidebar::row_base`):
- depth-indented flat tree (`▾`/`▸` chevrons for dirs, `  ` for files)
- folders `row_folder`, files `row_file`, open file `row_active` bold
- selected row: `row_selected_bg` + `row_selected_accent` left bar (explorer
  mode only); read-only outside `Mode::FileExplorer`
- click: folder toggles (explorer mode), file opens a buffer tab

**Sidebar header** (`render_sidebar_header`):
- uppercased root directory name, `sidebar_header` color, `sidebar_border`
  bottom hairline

**Empty state**: "(empty folder)" in `row_empty` (never silently blank)

**Inline prompt** (`render_explorer_prompt`): "New file:"/"Rename:"/"Delete? (y/n)"
in `prompt_label`, input in `prompt_input`

**Tab** (`render_tab`): `theme.background` active bg, `cursor` bottom accent,
`tab_active_text`/`tab_inactive_text` labels, `tab_dirty` dirty dot

**Canvas** (`canvas.rs`): `TOP_PAD=8`, `LEFT_PAD=10`, `LINE_NUMBER_WIDTH`
gutter, `border` gutter/code separator, `active_line` cursor-line highlight,
`gutter_active`/`gutter_fg` line numbers

**Status bar** (`status_bar.rs`): `26px`, rounded mode pill on
`theme.background`, `gutter_fg` separators, `sidebar_fg` empty indicator

**Modals** (`overlays.rs`, `overlays_grep.rs`): `1px` `border`, `8px` radius,
`mode_command` labels, `foreground` body, `search_match` selected-row bg

## Startup defaults

- `meow <file>` → `sidebar_open = false` (distraction-free canvas; `Ctrl+f` /
  `<Space>e` toggles).
- `meow <dir>` or `meow` → `sidebar_open = true`.

## Configuration ecosystem (`.meow/`)

meow supports a `.meow/` directory in the workspace (like `.vscode/`), plus a
global user config at `$XDG_CONFIG_HOME/meow/config.toml`. Resolution priority
(highest wins):

1. Runtime session changes (`:set`, `:theme`, `:theme <id>`).
2. Workspace config: `<workspace>/.meow/config.toml`.
3. Global user config: `~/.config/meow/config.toml`.
4. Built-in opinionated defaults.

Built-in defaults: `theme = "catppuccin-mocha"`, `dark_theme = "catppuccin-mocha"`,
`light_theme = "github-light"`, `font_family = "JetBrainsMono Nerd Font"`,
`font_size = 14.0` (clamped 10.0..=26.0), `line_height = 1.5` (clamped
1.1..=2.2), `wrap = true`, `line_numbers = true`, `relative_line_numbers = true`,
`minimap = true`, `tab_size = 4`, `expand_tab = true`, `ignore_case = false`,
`smart_case = true`.

### `.meow/` directory structure

- `.meow/config.toml` — `[editor]`, `[font]`, `[theme]`, `[theme.overrides]`
  (`accent`, `cursor`, `selection`), `[search]` (`exclude = [...]`).
- `.meow/themes/*.toml` — custom theme palettes (full `ThemeDef` schema), loaded
  alongside the 10 built-in themes.
- `.meow/themes/*.json` — VS Code `.json` color themes, auto-converted to
  `ThemeDef` and registered alongside built-ins and TOML themes.
- `.meow/tasks.toml` — project task runner (like `.vscode/tasks.json`).
  `[[task]] name = "..." command = "..." description = "..."`. Tasks surface
  automatically in `Ctrl+P` under the `TASK` category and can be run with
  `:task <name>`.
- `.meow/ignore` — gitignore-style extra patterns respected by the File
  Explorer, Fuzzy Finder, and Live Grep.
- `.meow/keymaps.toml` — custom key bindings
  (`[[keymap]] mode = "normal" keys = "..." command = "..."`). Loaded into the
  active key dispatcher; supported commands include `w`, `theme`, `config`,
  `find_files`, `live_grep`, `toggle_explorer`, `command_palette`, `quit`,
  `help.tutor`, `buffer.new-file`, `buffer.close-tab`.

### Config commands

- `:theme` — open the live-preview Theme Picker modal.
- `:theme <id>` — switch immediately (e.g. `:theme github-light`, `:theme auto`)
  and persist to the user config.
- `:config` — open `~/.config/meow/config.toml` in a tab (auto-creating a
  commented starter if missing).
- `:config reload` — reload global + workspace config live without restarting.
- `:meow init` / `:config local` — create `<workspace>/.meow/config.toml` +
  `.meow/tasks.toml` (auto-detecting project type), `.meow/ignore`, and
  `.meow/keymaps.toml` with commented defaults, then open the workspace config.

### Live Auto-Reload

Whenever the user saves (`:w` / `:w <path>`) a file inside
`~/.config/meow/` or `<workspace>/.meow/` (`config.toml`, `themes/*.toml`,
`themes/*.json`, `tasks.toml`, `keymaps.toml`, `ignore`), meow automatically
triggers `reload_config()` and shows a `"Config reloaded"` status-bar message.

### VS Code `.json` Theme Import

meow can import standard VS Code color theme `.json` files from
`~/.config/meow/themes/*.json` and `<workspace>/.meow/themes/*.json`. The
importer strips `//` line comments and trailing commas, parses with `serde_json`,
and maps VS Code `colors` (`editor.background`, `editor.foreground`,
`sideBar.background`, `focusBorder`, `editorCursor.foreground`, etc.) and
`tokenColors` scopes (`comment`, `keyword`, `string`, `entity.name.function`,
`entity.name.type`, `constant.numeric`, `variable`) into `ThemeDef`. Dark vs
light is auto-detected from the `type` field or background luminance.

Imported themes appear automatically in `:theme` and `Ctrl+P` with live preview
and color swatches, alongside the 10 built-in themes and any `.toml` custom
themes.

## Built-in themes

Ten curated themes (8 dark, 2 light). `catppuccin-mocha` is the initial default.

| Id | Name | Kind | Accent |
|---|---|---|---|
| catppuccin-mocha | Catppuccin Mocha | Dark | `#89b4fa` |
| one-dark-pro | One Dark Pro | Dark | `#61afef` |
| dracula | Dracula | Dark | `#bd93f9` |
| tokyo-night-storm | Tokyo Night Storm | Dark | `#7aa2f7` |
| github-dark | GitHub Dark | Dark | `#58a6ff` |
| nord | Nord | Dark | `#88c0d0` |
| gruvbox-dark | Gruvbox Dark | Dark | `#fabd2f` |
| rose-pine-moon | Rosé Pine Moon | Dark | `#c4a7e7` |
| github-light | GitHub Light | Light | `#0969da` |
| solarized-light | Solarized Light | Light | `#268bd2` |

The `auto` theme id resolves to the system preference (dark → catppuccin-mocha,
light → github-light), detected via `gsettings` or `GTK_THEME`.

## Future

`meow-luna` panels should reuse these tokens (`theme.rs`) and the 4px/8px
spacing grid so the suite reads as one product.
