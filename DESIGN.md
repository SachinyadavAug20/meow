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

## Future

`meow-luna` panels should reuse these tokens (`theme.rs`) and the 4px/8px
spacing grid so the suite reads as one product.
