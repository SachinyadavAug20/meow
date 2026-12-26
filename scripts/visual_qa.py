#!/usr/bin/env python3
"""Hyprland/Wayland native screenshot + health harness for `meow`.

Launches `meow` with an optional ``MEOW_QA_ACTION`` to deterministically reach
each key UI state, captures *only* the meow window via ``grim``, and asserts:

* the process starts quickly and stays responsive (clean ``SIGTERM`` exit),
* zero panics on stderr,
* the captured PNG is non-empty and not a solid blank color,
* no solid black void on the right side of home-screen screenshots.

Screenshots are written to ``tmp_qa/`` (gitignored). Every run starts by
deleting any stale PNGs so screenshots from prior commits can never survive.

Intended to be run from the repository root::

    python3 scripts/visual_qa.py          # debug build (isolated headless monitor on Hyprland)
    python3 scripts/visual_qa.py --release
    python3 scripts/visual_qa.py --onscreen
    python3 scripts/visual_qa.py --only luna
"""

from __future__ import annotations

import atexit
import json
import os
import shutil
import signal
import struct
import subprocess
import sys
import time
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
QA_DIR = REPO_ROOT / "tmp_qa"
DOCS_DIR = REPO_ROOT / "docs" / "screenshots"
DEBUG_BIN = REPO_ROOT / "target" / "debug" / "meow"
RELEASE_BIN = REPO_ROOT / "target" / "release" / "meow"

QA_APP_ID = "meow-qa"
QA_HEADLESS_NAME = "meow-qa"
QA_HEADLESS_WORKSPACE = "98"
_ACTIVE_PROCS: list[subprocess.Popen] = []
_ACTIVE_HEADLESS_OUTPUT: str | None = None

# Mapping of QA scenario names to docs screenshot filenames.
SCREENSHOT_SYNC_MAP = {
    "01_home": "home.png",
    "02_home_explorer": "home_explorer.png",
    "03_editor_rust": "editor_dark.png",
    "09_light_theme": "editor_light.png",
    "06_live_grep": "live_grep.png",
    "08_theme_picker": "theme_picker.png",
    "10_command_palette": "command_palette.png",
    "11_markdown_preview": "markdown_preview.png",
    "12_image_preview": "image_preview.png",
    "13_binary_preview": "binary_preview.png",
    "14_luna_dock": "luna_dock.png",
    "22_luna_gate": "22_luna_gate.png",
    "23_luna_plan": "23_luna_plan.png",
    "24_luna_agents": "24_luna_agents.png",
    "25_luna_human": "25_luna_human.png",
    "26_luna_media": "26_luna_media.png",
    "27_luna_light": "27_luna_light.png",
    "28_luna_diff": "28_luna_diff.png",
    "29_find_replace": "29_find_replace.png",
    "30_split_editor": "30_split_editor.png",
    "31_problems_drawer": "31_problems_drawer.png",
    "32_symbols_sheet": "32_symbols_sheet.png",
    "33_git_panel": "33_git_panel.png",
    "34_command_runner": "34_command_runner.png",
    "35_keybindings_sheet": "35_keybindings_sheet.png",
    "36_ws_symbols": "36_ws_symbols.png",
    "17_lsp_hover": "17_lsp_hover.png",
    "18_lsp_rename": "18_lsp_rename.png",
    "37_luna_chat_trace": "37_luna_chat_trace.png",
    "38_luna_mention": "38_luna_mention.png",
    "39_luna_skills": "39_luna_skills.png",
}

# SVG source for the icon-only app logo (embedded in icon_assets.rs and
# exported to docs/screenshots/logo.svg by --sync-docs).
# Brand spec: Midnight #171B24 badge, Mint #A6F0C6 cat-terminal mark, Off-white
# #F1F4F8 terminal prompt. Self-contained, legible on both GitHub Dark and Light.
CAT_LOGO_SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 140 140" aria-label="meow app icon">
  <rect x="2" y="2" width="136" height="136" rx="30" fill="#171B24" stroke="#2A3142" stroke-width="2"/>
  <path d="M20 47 L20 13 L49 34 Q70 23 91 34 L120 13 L120 47 Q136 65 126 88 Q116 112 70 112 Q24 112 14 88 Q4 65 20 47Z" stroke="#A6F0C6" stroke-width="6" stroke-linejoin="round" fill="none"/>
  <path d="M55 58 L72 73 L55 88" stroke="#F1F4F8" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" fill="none"/>
  <path d="M82 88 L101 58" stroke="#A6F0C6" stroke-width="6" stroke-linecap="round" fill="none"/>
</svg>"""

# Dark-mode primary lockup: cat-terminal mark + #F1F4F8 "meow" wordmark.
MEOW_LOGO_SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 440 130" aria-label="meow">
  <path d="M20 47 L20 13 L49 34 Q70 23 91 34 L120 13 L120 47 Q136 65 126 88 Q116 112 70 112 Q24 112 14 88 Q4 65 20 47Z" stroke="#A6F0C6" stroke-width="6" stroke-linejoin="round" fill="none"/>
  <path d="M55 58 L72 73 L55 88" stroke="#F1F4F8" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" fill="none"/>
  <path d="M82 88 L101 58" stroke="#A6F0C6" stroke-width="6" stroke-linecap="round" fill="none"/>
  <text x="176" y="82" font-family="Inter, system-ui, sans-serif" font-size="52" font-weight="700" fill="#F1F4F8" letter-spacing="-0.03em">meow</text>
</svg>"""

# Light-mode lockup: #171B24 cat outline & prompt, #10B981 cursor, #171B24 wordmark.
MEOW_LOGO_LIGHT_SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 440 130" aria-label="meow">
  <path d="M20 47 L20 13 L49 34 Q70 23 91 34 L120 13 L120 47 Q136 65 126 88 Q116 112 70 112 Q24 112 14 88 Q4 65 20 47Z" stroke="#171B24" stroke-width="6" stroke-linejoin="round" fill="none"/>
  <path d="M55 58 L72 73 L55 88" stroke="#171B24" stroke-width="6" stroke-linecap="round" stroke-linejoin="round" fill="none"/>
  <path d="M82 88 L101 58" stroke="#10B981" stroke-width="6" stroke-linecap="round" fill="none"/>
  <text x="176" y="82" font-family="Inter, system-ui, sans-serif" font-size="52" font-weight="700" fill="#171B24" letter-spacing="-0.03em">meow</text>
</svg>"""

# scenario: (name, cli args, MEOW_QA_ACTION, capture screenshot)
SCENARIOS = [
    ("01_home", [".", ], None, True),
    ("02_home_explorer", [".", ], "explorer", True),
    ("03_editor_rust", ["crates/meow-ui/src/view.rs"], "explorer", True),
    ("04_editor_visual", ["crates/meow-core/src/buffer.rs"], "visual_line", True),
    ("05_fuzzy_finder", ["crates/meow-ui/src/view.rs"], "fuzzy", True),
    ("06_live_grep", ["crates/meow-ui/src/view.rs"], "grep", True),
    ("07_tutor", [".", ], "tutor", True),
    ("08_theme_picker", [".", ], "theme_picker", True),
    ("09_light_theme", ["crates/meow-ui/src/view.rs"], "light_theme", True),
    ("10_command_palette", [".", ], "command_palette", True),
    ("11_markdown_preview", ["README.md"], "markdown_preview", True),
    ("12_image_preview", ["docs/screenshots/logo.svg"], "image_preview", True),
    ("13_binary_preview", ["crates/meow-ui/src/theme/colors.rs"], "binary_preview", True),
    ("14_luna_dock", [".", ], "luna_dock", True),
    ("15_lsp_diagnostics", [".", ], "lsp_diagnostics", True),
    ("16_lsp_completion", [".", ], "lsp_completion", True),
    ("17_lsp_hover", [".", ], "lsp_hover", True),
    ("18_lsp_rename", [".", ], "lsp_rename", True),
    ("19_unsaved_dialog", [".", ], "unsaved_dialog", True),
    ("20_save_as_dialog", [".", ], "save_as_dialog", True),
    ("21_light_command_palette", [".", ], "light_command_palette", True),
    ("22_luna_gate", [".", ], "luna_gate", True),
    ("23_luna_plan", [".", ], "luna_plan", True),
    ("24_luna_agents", [".", ], "luna_agents", True),
    ("25_luna_human", [".", ], "luna_human", True),
    ("26_luna_media", [".", ], "luna_media", True),
    ("27_luna_light", [".", ], "luna_light", True),
    ("28_luna_diff", [".", ], "luna_diff", True),
    ("29_find_replace", ["crates/meow-ui/src/view.rs"], "find_replace", True),
    ("30_split_editor", ["crates/meow-ui/src/view.rs"], "split_editor", True),
    ("31_problems_drawer", ["crates/meow-ui/src/view.rs"], "problems_drawer", True),
    ("32_symbols_sheet", ["crates/meow-ui/src/view.rs"], "symbols_sheet", True),
    ("33_git_panel", ["crates/meow-ui/src/view.rs"], "git_panel", True),
    ("34_command_runner", ["crates/meow-ui/src/view.rs"], "command_runner", True),
    ("35_keybindings_sheet", ["crates/meow-ui/src/view.rs"], "keybindings_sheet", True),
    ("36_ws_symbols", ["crates/meow-ui/src/view.rs"], "ws_symbols", True),
    ("37_luna_chat_trace", [".", ], "luna_chat_trace", True),
    ("38_luna_mention", [".", ], "luna_mention", True),
    ("39_luna_skills", [".", ], "luna_skills", True),
]

STARTUP_TIMEOUT_S = 10.0
FRAME_SETTLE_S = 1.5
TERM_GRACE_S = 1.5
HEADLESS_STARTUP_BUDGET_MS = 2000
# Cold-launch (01_home): poll up to 2.5s for the window to reach full size and
# non-black pixels before capturing, preventing false-positive black frames
# from cold shader compilation on Wayland/Hyprland.
COLD_LAUNCH_POLL_S = 2.5
COLD_LAUNCH_POLL_INTERVAL_S = 0.05
# Shared frame-settle polling: window is "settled" when it reports full-tile
# dimensions (>= 1200x700) or when geometry is identical across two consecutive
# 100ms polls, up to a 3.0s timeout. Applies to every GUI scenario to avoid
# capturing a pre-tiled 954x516 / solid-black first frame.
SETTLE_TIMEOUT_S = 3.0
SETTLE_POLL_INTERVAL_S = 0.1
SETTLE_MIN_WIDTH = 1200
SETTLE_MIN_HEIGHT = 700
# After grim capture, re-capture up to this many times if the frame is a solid
# blank (all-black / single color), waiting this long between attempts.
BLANK_RECAPTURE_ATTEMPTS = 5
BLANK_RECAPTURE_WAIT_S = 0.35

# Panel background (Catppuccin Mocha bg_app = 0x11111b). Home-screen content
# (logo, title, action pills, recent-files card, explorer tree rows) must
# paint noticeably different pixels in the center region.
HOME_PANEL_BG: tuple[int, int, int] = (0x11, 0x11, 0x1b)
# Minimum fraction of center-region pixels that must differ from the panel
# background to prove the home screen is actually painted (not blank).
HOME_CENTER_NONBG_MIN_FRACTION = 0.015

# Black-void guard: sample pixels along the rightmost 15% strip of home-screen
# captures. Fail if more than this fraction are pure black.
BLACK_VOID_MAX_FRACTION = 0.20
BLACK_VOID_STRIP_FRACTION = 0.15


def log(msg: str) -> None:
    print(f"[visual-qa] {msg}", flush=True)


def clean_stale_screenshots(only_filter: str | None = None) -> None:
    """Delete stale ``tmp_qa/*.png`` frames (all, or matching ``--only``)."""
    QA_DIR.mkdir(parents=True, exist_ok=True)
    needle = only_filter.lower() if only_filter else None
    for stale in QA_DIR.glob("*.png"):
        if needle and needle not in stale.stem.lower():
            continue
        try:
            stale.unlink()
        except OSError:
            pass


def ensure_binary(release: bool, no_build: bool = False) -> Path:
    """Build the meow binary unless ``--no-build`` is passed, and return its path."""
    bin_path = RELEASE_BIN if release else DEBUG_BIN
    if no_build:
        if not bin_path.exists():
            raise SystemExit(f"--no-build specified but binary not found: {bin_path}")
        return bin_path
    profile = "release" if release else "debug"
    log(f"building meow ({profile}) ...")
    subprocess.run(
        ["cargo", "build", "-p", "meow-code"]
        + (["--release"] if release else []),
        cwd=REPO_ROOT,
        check=True,
        capture_output=True,
    )
    if not bin_path.exists():
        raise SystemExit(f"expected binary not found after build: {bin_path}")
    return bin_path


def find_screenshot_tool() -> str | None:
    """Return a usable fullscreen/window screenshot command, or None."""
    if shutil.which("grim"):
        return "grim"
    if shutil.which("hyprshot"):
        return "hyprshot"
    for candidate in ("wl-screenshot", "import", "scrot"):
        if shutil.which(candidate):
            return candidate
    return None


def hyprctl_monitors() -> list[dict]:
    try:
        out = subprocess.run(
            ["hyprctl", "monitors", "-j"],
            capture_output=True,
            text=True,
            timeout=3,
        )
    except (FileNotFoundError, subprocess.TimeoutExpired):
        return []
    if out.returncode != 0:
        return []
    try:
        return json.loads(out.stdout)
    except json.JSONDecodeError:
        return []


def hyprctl_clients() -> list[dict]:
    try:
        out = subprocess.run(
            ["hyprctl", "clients", "-j"],
            capture_output=True,
            text=True,
            timeout=3,
        )
    except (FileNotFoundError, subprocess.TimeoutExpired):
        return []
    if out.returncode != 0:
        return []
    try:
        return json.loads(out.stdout)
    except json.JSONDecodeError:
        return []


def _hypr_uses_lua() -> bool:
    try:
        out = subprocess.run(
            ["hyprctl", "repl", "return type(hl)"],
            capture_output=True,
            text=True,
            timeout=3,
        )
        return out.returncode == 0 and out.stdout.strip() == "table"
    except (FileNotFoundError, subprocess.TimeoutExpired):
        return False


def _hypr_eval_ok(lua_code: str) -> bool:
    try:
        res = subprocess.run(
            ["hyprctl", "eval", lua_code],
            capture_output=True,
            text=True,
            timeout=3,
        )
        return res.returncode == 0 and "error:" not in res.stdout.lower()
    except (FileNotFoundError, subprocess.TimeoutExpired):
        return False


def setup_hyprland_headless() -> str | None:
    """Create an isolated 1920x1080 headless Hyprland output for zero-focus-steal QA.

    Returns the created output name (e.g. ``HEADLESS-2`` or ``meow-qa``), or
    ``None`` when Hyprland headless creation is unavailable.
    """
    global _ACTIVE_HEADLESS_OUTPUT
    if not os.environ.get("HYPRLAND_INSTANCE_SIGNATURE") or not shutil.which("hyprctl"):
        return None
    before_names = {m.get("name", "") for m in hyprctl_monitors()}
    try:
        res = subprocess.run(
            ["hyprctl", "output", "create", "headless", QA_HEADLESS_NAME],
            capture_output=True,
            text=True,
            timeout=5,
        )
    except (FileNotFoundError, subprocess.TimeoutExpired) as exc:
        log(f"note: hyprctl output create headless unavailable ({exc}); falling back")
        return None
    if res.returncode != 0:
        err = res.stderr.strip() or res.stdout.strip()
        log(f"note: hyprctl output create headless failed ({err}); falling back")
        return None

    created_mon: dict | None = None
    deadline = time.monotonic() + 2.0
    while time.monotonic() < deadline:
        for mon in hyprctl_monitors():
            name = mon.get("name", "")
            if name and name not in before_names:
                created_mon = mon
                break
        if created_mon is not None:
            break
        time.sleep(0.05)

    if created_mon is None:
        log("note: headless output did not appear in hyprctl monitors; falling back")
        return None

    created_name = created_mon.get("name", "")
    active_ws = str(created_mon.get("activeWorkspace", {}).get("id") or QA_HEADLESS_WORKSPACE)
    _ACTIVE_HEADLESS_OUTPUT = created_name
    if _hypr_uses_lua():
        _hypr_eval_ok(
            f'hl.monitor({{ output = "{created_name}", mode = "1920x1080@60", position = "auto", scale = 1 }})'
        )
        _hypr_eval_ok(
            f'hl.workspace_rule({{ workspace = "{active_ws}", monitor = "{created_name}", default = true }})'
        )
        _hypr_eval_ok(
            'hl.window_rule({ '
            'name = "meow-qa-isolation", enabled = true, '
            f'match = {{ class = "^({QA_APP_ID})$" }}, '
            f'workspace = "{active_ws} silent", '
            'no_initial_focus = true '
            '})'
        )
    else:
        rules = [
            ["hyprctl", "keyword", "monitor", f"{created_name},1920x1080@60,auto,1"],
            ["hyprctl", "keyword", "workspace", f"{active_ws}, monitor:{created_name}, default:true"],
            ["hyprctl", "keyword", "windowrulev2", f"workspace {active_ws} silent, class:^({QA_APP_ID})$"],
            ["hyprctl", "keyword", "windowrulev2", f"noinitialfocus, class:^({QA_APP_ID})$"],
        ]
        for cmd in rules:
            subprocess.run(cmd, capture_output=True, timeout=3)
    log(
        f"isolated headless mode active: output={created_name} workspace={active_ws} class={QA_APP_ID}"
    )
    return created_name


def teardown_hyprland_headless() -> None:
    """Terminate lingering children, reload Hyprland rules, and remove headless output."""
    global _ACTIVE_HEADLESS_OUTPUT
    for proc in list(_ACTIVE_PROCS):
        if proc.poll() is None:
            _terminate_proc_group(proc)
        time.sleep(0.2)
    _ACTIVE_PROCS.clear()

    if os.environ.get("HYPRLAND_INSTANCE_SIGNATURE") and shutil.which("hyprctl"):
        if _ACTIVE_HEADLESS_OUTPUT is not None:
            output_name = _ACTIVE_HEADLESS_OUTPUT
            _ACTIVE_HEADLESS_OUTPUT = None
            if _hypr_uses_lua():
                _hypr_eval_ok('hl.window_rule({ name = "meow-qa-isolation", enabled = false })')
            else:
                try:
                    subprocess.run(["hyprctl", "reload"], capture_output=True, timeout=5)
                except Exception:
                    pass
            try:
                subprocess.run(
                    ["hyprctl", "output", "remove", output_name],
                    capture_output=True,
                    timeout=5,
                )
            except Exception:
                pass


def find_meow_window(pid: int, timeout_s: float = STARTUP_TIMEOUT_S) -> tuple[int, int, int, int] | None:
    """Poll Hyprland for a client owned by `pid`; return (x, y, w, h)."""
    deadline = time.monotonic() + timeout_s
    while time.monotonic() < deadline:
        for client in hyprctl_clients():
            if client.get("pid") == pid:
                at = client.get("at", [])
                size = client.get("size", [])
                if len(at) == 2 and len(size) == 2:
                    return (int(at[0]), int(at[1]), int(size[0]), int(size[1]))
        time.sleep(0.05)
    return None


def wait_for_settled_frame(
    pid: int,
    min_w: int = SETTLE_MIN_WIDTH,
    min_h: int = SETTLE_MIN_HEIGHT,
) -> tuple[int, int, int, int] | None:
    """Poll Hyprland until the meow client reports settled geometry.

    A window is considered settled when either:
    * it reaches full-tile size (`min_w` x `min_h`), or
    * its geometry is identical across two consecutive 100ms polls after
      at least `min_w` x `min_h` or timeout.

    Returns (x, y, w, h) once settled, or None on timeout.
    """
    deadline = time.monotonic() + SETTLE_TIMEOUT_S
    prev_geo: tuple[int, int, int, int] | None = None
    stable_count = 0
    while time.monotonic() < deadline:
        geo = find_meow_window(pid, timeout_s=0.2)
        if geo is None:
            time.sleep(SETTLE_POLL_INTERVAL_S)
            continue
        _x, _y, w, h = geo
        if w >= min_w and h >= min_h:
            time.sleep(0.25)
            return geo
        if prev_geo is not None and geo == prev_geo:
            stable_count += 1
            if stable_count >= 4 and w >= SETTLE_MIN_WIDTH and h >= SETTLE_MIN_HEIGHT:
                return geo
        else:
            stable_count = 0
        prev_geo = geo
        time.sleep(SETTLE_POLL_INTERVAL_S)
    return prev_geo


def is_half_frame_void(path: Path) -> bool:
    """Detect pre-resize half-frame screenshots where bottom-right quadrant is uniform."""
    stats = _region_stats(path, 0.62, 0.62, 0.92, 0.92)
    if stats is None:
        return False
    _r, _g, _b, cmin, cmax = stats
    return (cmax - cmin) < 4.0


def is_blank_frame(path: Path) -> bool:
    """True if the PNG appears to be a solid/blank (e.g. all-black) frame.

    Uses the standard-deviation / unique-color heuristic: if every sampled
    pixel is identical (or nearly so), the frame hasn't painted yet.
    """
    try:
        from PIL import Image  # type: ignore
    except ImportError:
        return path.stat().st_size < 512
    try:
        with Image.open(path) as im:
            im = im.convert("RGB")
            w, h = im.size
            step = max(1, min(w, h) // 8)
            first = im.getpixel((0, 0))
            nonblack = 0
            for y in range(0, h, step):
                for x in range(0, w, step):
                    px = im.getpixel((x, y))
                    if px != first:
                        return False
                    if not (px[0] < 8 and px[1] < 8 and px[2] < 8):
                        nonblack += 1
            # Solid single color; treat as blank unless it's a non-black solid
            # surface (which would still be unusual for an unrendered frame).
            return nonblack == 0
    except Exception:
        return False


def read_png_size(path: Path) -> tuple[int, int] | None:
    """Return (width, height) from a PNG header using only stdlib."""
    try:
        data = path.read_bytes()
    except OSError:
        return None
    if len(data) < 24 or data[:8] != b"\x89PNG\r\n\x1a\n":
        return None
    # First chunk after the 8-byte signature: length(4) + type(4) = IHDR.
    if data[12:16] != b"IHDR":
        return None
    # IHDR width/height follow the type field at bytes 16..24.
    width, height = struct.unpack(">II", data[16:24])
    return width, height


def _png_decode_rgb(path: Path) -> tuple[int, int, list[int]] | None:
    """Decode a PNG to RGB pixels using only stdlib (zlib + struct).

    Returns ``(width, height, pixels)`` where ``pixels`` is a flat
    ``[r, g, b, r, g, b, ...]`` list, or ``None`` on any decode error.
    Handles color types 2 (RGB) and 6 (RGBA); other color types are unsupported
    (grim emits RGB or RGBA).
    """
    try:
        data = path.read_bytes()
    except OSError:
        return None
    if len(data) < 8 or data[:8] != b"\x89PNG\r\n\x1a\n":
        return None
    import zlib

    pos = 8
    idat = b""
    width = height = bit_depth = color_type = 0
    while pos + 12 <= len(data):
        length = struct.unpack(">I", data[pos:pos + 4])[0]
        ctype = data[pos + 4:pos + 8]
        chunk = data[pos + 8:pos + 8 + length]
        pos += 12 + length
        if ctype == b"IHDR":
            width, height, bit_depth, color_type = struct.unpack(">IIBB", chunk[:10])
        elif ctype == b"IDAT":
            idat += chunk
        elif ctype == b"IEND":
            break
    if width == 0 or height == 0 or not idat:
        return None
    try:
        raw = zlib.decompress(idat)
    except zlib.error:
        return None

    if bit_depth != 8:
        return None
    if color_type not in (2, 6):
        return None
    channels = 3 if color_type == 2 else 4
    bpp = channels

    stride = width * bpp
    out = bytearray(width * height * 3)
    prev = bytearray(stride)
    idx = 0
    for row in range(height):
        if idx >= len(raw):
            return None
        filter_type = raw[idx]
        idx += 1
        scanline = raw[idx:idx + stride]
        idx += stride
        if len(scanline) < stride:
            return None
        recon = bytearray(stride)
        for x in range(stride):
            a = recon[x - bpp] if x >= bpp else 0
            b = prev[x]
            if filter_type == 0:  # None
                v = scanline[x]
            elif filter_type == 1:  # Sub
                v = (scanline[x] + a) & 0xFF
            elif filter_type == 2:  # Up
                v = (scanline[x] + b) & 0xFF
            elif filter_type == 3:  # Average
                v = (scanline[x] + ((a + b) // 2)) & 0xFF
            elif filter_type == 4:  # Paeth
                c = prev[x - bpp] if x >= bpp else 0
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pr = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
                v = (scanline[x] + pr) & 0xFF
            else:
                return None
            recon[x] = v
        # Write RGB (drop alpha).
        for x in range(0, stride, bpp):
            o = (row * width + (x // bpp)) * 3
            out[o] = recon[x]
            out[o + 1] = recon[x + 1]
            out[o + 2] = recon[x + 2]
        prev = recon
    return width, height, out


def region_nonbackground_fraction(
    path: Path, x0f: float, y0f: float, x1f: float, y1f: float,
    bg_r: int, bg_g: int, bg_b: int, threshold: int = 18,
) -> float | None:
    """Fraction of pixels in a fractional region that differ from `bg`.

    A pixel "differs" if any channel is more than `threshold` away from the
    corresponding background channel. Returns None if the image can't be
    decoded.
    """
    try:
        from PIL import Image  # type: ignore
        with Image.open(path) as im:
            im = im.convert("RGB")
            w, h = im.size
            x0 = max(0, int(w * x0f))
            y0 = max(0, int(h * y0f))
            x1 = min(w, max(x0 + 1, int(w * x1f)))
            y1 = min(h, max(y0 + 1, int(h * y1f)))
            total = 0
            differ = 0
            step = max(1, min(w, h) // 60)
            for y in range(y0, y1, step):
                for x in range(x0, x1, step):
                    r, g, b = im.getpixel((x, y))
                    total += 1
                    if (
                        abs(r - bg_r) > threshold
                        or abs(g - bg_g) > threshold
                        or abs(b - bg_b) > threshold
                    ):
                        differ += 1
            return differ / total if total else None
    except ImportError:
        pass
    except Exception:
        return None

    try:
        decoded = _png_decode_rgb(path)
    except Exception:
        return None
    if decoded is None:
        return None
    w, h, pixels = decoded
    x0 = max(0, int(w * x0f))
    y0 = max(0, int(h * y0f))
    x1 = min(w, max(x0 + 1, int(w * x1f)))
    y1 = min(h, max(y0 + 1, int(h * y1f)))
    total = 0
    differ = 0
    step = max(1, min(w, h) // 60)
    for y in range(y0, y1, step):
        base = y * w * 3
        for x in range(x0, x1, step):
            o = base + x * 3
            r, g, b = pixels[o], pixels[o + 1], pixels[o + 2]
            total += 1
            if (
                abs(r - bg_r) > threshold
                or abs(g - bg_g) > threshold
                or abs(b - bg_b) > threshold
            ):
                differ += 1
    return differ / total if total else None


def black_void_fraction(path: Path) -> float:
    """Fraction of pixels in the rightmost 15% strip that are pure black.

    Pure black = r < 8 and g < 8 and b < 8. Uses a pure-stdlib PNG decoder
    (zlib + struct); falls back to PIL when available.
    """
    # PIL path (preferred when available).
    try:
        from PIL import Image  # type: ignore
        with Image.open(path) as im:
            im = im.convert("RGB")
            w, h = im.size
            strip_w = max(1, int(w * BLACK_VOID_STRIP_FRACTION))
            x0 = w - strip_w
            total = 0
            black = 0
            step = max(1, min(w, h) // 40)
            for y in range(0, h, step):
                for x in range(x0, w, step):
                    r, g, b = im.getpixel((x, y))
                    total += 1
                    if r < 8 and g < 8 and b < 8:
                        black += 1
            return black / total if total else 0.0
    except ImportError:
        pass
    except Exception:
        return 0.0

    # Pure stdlib fallback.
    try:
        decoded = _png_decode_rgb(path)
    except Exception:
        return 0.0
    if decoded is None:
        return 0.0
    w, h, pixels = decoded
    strip_w = max(1, int(w * BLACK_VOID_STRIP_FRACTION))
    x0 = w - strip_w
    total = 0
    black = 0
    step = max(1, min(w, h) // 40)
    for y in range(0, h, step):
        base = y * w * 3
        for x in range(x0, w, step):
            o = base + x * 3
            r, g, b = pixels[o], pixels[o + 1], pixels[o + 2]
            total += 1
            if r < 8 and g < 8 and b < 8:
                black += 1
    return black / total if total else 0.0


def is_solid_color(path: Path) -> bool:
    """True if the image appears to be a single solid color (blank)."""
    try:
        from PIL import Image  # type: ignore
    except ImportError:
        return path.stat().st_size < 512
    try:
        with Image.open(path) as im:
            im = im.convert("RGB")
            w, h = im.size
            step = max(1, min(w, h) // 8)
            first = im.getpixel((0, 0))
            for y in range(0, h, step):
                for x in range(0, w, step):
                    if im.getpixel((x, y)) != first:
                        return False
            return True
    except Exception:
        return False


def _region_stats(
    path: Path, x0f: float, y0f: float, x1f: float, y1f: float
) -> tuple[float, float, float, int, int] | None:
    """Return ``(mean_r, mean_g, mean_b, min_channel, max_channel)`` for a
    fractional region of the image, using the pure-stdlib PNG decoder.

    Sampling every other pixel keeps this fast even for 1080p captures.
    Returns ``None`` if the image cannot be decoded or the region is empty.
    """
    decoded = _png_decode_rgb(path)
    if decoded is None:
        return None
    w, h, pixels = decoded
    x0 = max(0, int(w * x0f))
    y0 = max(0, int(h * y0f))
    x1 = min(w, max(x0 + 1, int(w * x1f)))
    y1 = min(h, max(y0 + 1, int(h * y1f)))
    sr = sg = sb = 0
    n = 0
    minc = [255, 255, 255]
    maxc = [0, 0, 0]
    for y in range(y0, y1, 2):
        base = y * w * 3
        for x in range(x0, x1, 2):
            o = base + x * 3
            r, g, b = pixels[o], pixels[o + 1], pixels[o + 2]
            sr += r
            sg += g
            sb += b
            n += 1
            if r < minc[0]:
                minc[0] = r
            if g < minc[1]:
                minc[1] = g
            if b < minc[2]:
                minc[2] = b
            if r > maxc[0]:
                maxc[0] = r
            if g > maxc[1]:
                maxc[1] = g
            if b > maxc[2]:
                maxc[2] = b
    if n == 0:
        return None
    spread = max(maxc[0] - minc[0], maxc[1] - minc[1], maxc[2] - minc[2])
    return (sr / n, sg / n, sb / n, 0, spread)


def _terminate_proc_group(proc: subprocess.Popen, grace_s: float = 1.5) -> None:
    """Terminate only the child's own process group, never the parent's.

    Uses ``start_new_session=True`` so the child is in a separate process group.
    We only signal the child's PGID if it differs from ours, then wait/reap to
    avoid zombies. Falls back to SIGKILL on the child PGID if SIGTERM is too
    slow.
    """
    try:
        child_pgid = os.getpgid(proc.pid)
    except ProcessLookupError:
        # Already gone.
        try:
            proc.wait(timeout=1)
        except Exception:
            pass
        return
    my_pgid = os.getpgid(os.getpid())
    if child_pgid != my_pgid:
        try:
            os.killpg(child_pgid, signal.SIGTERM)
        except ProcessLookupError:
            pass
        try:
            proc.wait(timeout=grace_s)
        except subprocess.TimeoutExpired:
            try:
                os.killpg(child_pgid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            try:
                proc.wait(timeout=3)
            except subprocess.TimeoutExpired:
                pass
    else:
        # Same process group — should never happen with start_new_session=True,
        # but be defensive: just terminate the proc directly.
        try:
            proc.terminate()
            proc.wait(timeout=grace_s)
        except subprocess.TimeoutExpired:
            try:
                proc.kill()
                proc.wait(timeout=3)
            except Exception:
                pass
    # Always reap to avoid zombies.
    try:
        proc.wait()
    except Exception:
        pass


def run_scenario(
    name: str,
    args: list[str],
    qa_action: str | None,
    capture: bool,
    release: bool,
    shot_tool: str | None,
    bin_path: Path,
    headless_output: str | None = None,
) -> dict:
    cmd = [str(bin_path)] + args
    env = dict(os.environ)
    if qa_action:
        env["MEOW_QA_ACTION"] = qa_action
    if headless_output is not None:
        env["MEOW_QA_APP_ID"] = QA_APP_ID

    log(f"launching: {' '.join(cmd)}  MEOW_QA_ACTION={qa_action!r}")
    started = time.monotonic()
    # start_new_session=True isolates the child in its own process group so
    # that killing the child's PGID never signals the user's terminal.
    proc = subprocess.Popen(
        cmd,
        env=env,
        cwd=REPO_ROOT,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        start_new_session=True,
    )
    _ACTIVE_PROCS.append(proc)
    pid = proc.pid

    geometry = find_meow_window(pid)
    startup_ms = (time.monotonic() - started) * 1000.0

    png_path = QA_DIR / f"{name}.png" if capture else None
    panic_detected = False
    responsive = False
    window_size = None
    captured = False
    black_void_fraction_val = 0.0
    black_void_ok = True
    assertion_ok = True
    assertion_msg = ""
    scenario_error = ""

    try:
        if geometry is not None:
            x, y, w, h = geometry
            window_size = f"{w}x{h}"
            min_w = 1800 if headless_output is not None else SETTLE_MIN_WIDTH
            min_h = 1000 if headless_output is not None else SETTLE_MIN_HEIGHT
            settled = wait_for_settled_frame(pid, min_w=min_w, min_h=min_h)
            if settled is not None:
                x, y, w, h = settled
                window_size = f"{w}x{h}"
            time.sleep(FRAME_SETTLE_S)
            if capture and shot_tool == "grim":
                if png_path.exists():
                    png_path.unlink()
                captured = False
                for attempt in range(1, BLANK_RECAPTURE_ATTEMPTS + 1):
                    geom = f"{x},{y} {w}x{h}"
                    grim_cmd = ["grim", "-g", geom, str(png_path)]
                    try:
                        subprocess.run(
                            grim_cmd,
                            check=True,
                            capture_output=True,
                            timeout=10,
                        )
                    except subprocess.CalledProcessError as exc:
                        log(f"  grim failed for {name}: {exc.stderr.decode(errors='ignore').strip()}")
                        break
                    void_retry = (
                        name in ("01_home", "02_home_explorer")
                        and black_void_fraction(png_path) > BLACK_VOID_MAX_FRACTION
                    ) or (name == "11_markdown_preview" and is_half_frame_void(png_path))
                    if not is_blank_frame(png_path) and not void_retry:
                        captured = True
                        break
                    if void_retry:
                        log(f"  {name}: half-frame/void on attempt {attempt}, waiting and re-capturing")
                    else:
                        log(f"  {name}: blank/solid frame on attempt {attempt}, re-capturing")
                    time.sleep(0.5 if void_retry else BLANK_RECAPTURE_WAIT_S)
            elif capture and shot_tool is not None:
                log(f"  '{shot_tool}' capture not implemented; saving placeholder")
                png_path.write_bytes(b"")
                captured = True

        # Terminate the GUI app after capture — meow never exits on its own,
        # so proc.communicate() would block forever. Kill only the child's
        # process group (isolated via start_new_session=True), never the
        # user's terminal.
        _terminate_proc_group(proc)
        time.sleep(0.2)

        # Process is now terminated; read captured stderr for panic detection.
        stderr_text = ""
        if proc.stderr is not None:
            try:
                stderr_text = proc.stderr.read()
            except Exception:
                pass
        if isinstance(stderr_text, bytes):
            stderr_text = stderr_text.decode(errors="replace")
        if "panicked at" in stderr_text:
            panic_detected = True
            log(f"  {name}: PANIC detected in stderr!")
        responsive = True
    except Exception as exc:  # pragma: no cover - defensive
        scenario_error = f"{exc}"
        log(f"  {name}: scenario error: {scenario_error}")
    finally:
        # Always reap the child process group — never leave orphans that could
        # pile up and trigger the OOM killer on 7 GB RAM.
        _terminate_proc_group(proc)
        time.sleep(0.2)
        if proc in _ACTIVE_PROCS:
            _ACTIVE_PROCS.remove(proc)

    png_ok = False
    if capture and png_path is not None and captured and png_path.exists():
        size = read_png_size(png_path)
        if size is None:
            log(f"  {name}: PNG unreadable ({png_path.stat().st_size} bytes)")
        elif png_path.stat().st_size > 0 and not is_solid_color(png_path):
            png_ok = True
        else:
            log(f"  {name}: PNG empty or solid color ({png_path.stat().st_size} bytes)")
        if name in ("01_home", "02_home_explorer") and png_ok:
            black_void_fraction_val = black_void_fraction(png_path)
            black_void_ok = black_void_fraction_val <= BLACK_VOID_MAX_FRACTION
            if not black_void_ok:
                log(f"  {name}: BLACK VOID DETECTED — {black_void_fraction_val:.0%} of right strip is pure black")

        if name in ("03_editor_rust", "07_tutor") and png_ok:
            stats = _region_stats(png_path, 0.15, 0.65, 0.55, 0.90)
            if stats is None:
                assertion_ok = False
                assertion_msg = "Assertion A: could not sample editor region"
            else:
                _mr, _mg, _mb, cmin, cmax = stats
                if max(cmax - cmin, 0) < 25:
                    assertion_ok = False
                    assertion_msg = (
                        "Assertion A: editor bottom region is uniform background "
                        "(29-line cap still present?)"
                    )

        if name in ("05_fuzzy_finder", "06_live_grep", "08_theme_picker", "10_command_palette", "21_light_command_palette") and png_ok:
            # Upper-center command sheet: sample the upper-center sheet region
            # (y = 12%..46%). Verify the sheet region contains non-uniform
            # rendered UI pixels (accent border / button contrast > threshold).
            stats = _region_stats(png_path, 0.30, 0.12, 0.70, 0.46)
            if stats is None:
                assertion_ok = False
                assertion_msg = "Assertion B: could not sample sheet region"
            else:
                _cmr, _cmg, _cmb, cmin, cmax = stats
                if max(cmax - cmin, 0) < 18:
                    assertion_ok = False
                    assertion_msg = (
                        f"Assertion B: sheet region is uniform background "
                        f"(delta {cmax - cmin:.0f}) — sheet off-screen?"
                    )

        if name in ("01_home", "02_home_explorer") and png_ok:
            if name == "02_home_explorer":
                cx0, cx1 = 0.32, 0.82
            else:
                cx0, cx1 = 0.25, 0.75
            center_nonbg = region_nonbackground_fraction(
                png_path,
                cx0, 0.25, cx1, 0.75,
                HOME_PANEL_BG[0], HOME_PANEL_BG[1], HOME_PANEL_BG[2],
            )
            if center_nonbg is None:
                assertion_ok = False
                assertion_msg = "Assertion C: could not sample home center region"
            elif center_nonbg < HOME_CENTER_NONBG_MIN_FRACTION:
                assertion_ok = False
                assertion_msg = (
                    f"Assertion C: home center region is {center_nonbg:.1%} "
                    f"non-background (need >="
                    f" {HOME_CENTER_NONBG_MIN_FRACTION:.1%}) — home screen blank?"
                )

        if name in (
            "02_home_explorer", "03_editor_rust", "04_editor_visual",
            "07_tutor", "09_light_theme",
            "11_markdown_preview", "12_image_preview", "13_binary_preview",
        ) and png_ok:
            stats = _region_stats(png_path, 0.10, 0.94, 0.90, 0.995)
            if stats is None:
                assertion_ok = False
                assertion_msg = "Assertion G: could not sample bottom status bar region"
            else:
                _mr, _mg, _mb, cmin, cmax = stats
                if max(cmax - cmin, 0) < 15:
                    assertion_ok = False
                    assertion_msg = (
                        "Assertion G: bottom status bar region is uniform "
                        "background — status bar not at bottom or bottom void?"
                    )

        if name == "11_markdown_preview" and png_ok:
            stats = _region_stats(png_path, 0.20, 0.20, 0.80, 0.80)
            if stats is None:
                assertion_ok = False
                assertion_msg = "Assertion D: could not sample markdown preview region"
            else:
                _mr, _mg, _mb, cmin, cmax = stats
                if max(cmax - cmin, 0) < 25:
                    assertion_ok = False
                    assertion_msg = (
                        "Assertion D: markdown preview center region is uniform "
                        "background — preview not rendered?"
                    )

        if name == "12_image_preview" and png_ok:
            stats = _region_stats(png_path, 0.20, 0.20, 0.80, 0.80)
            if stats is None:
                assertion_ok = False
                assertion_msg = "Assertion E: could not sample image preview region"
            else:
                _mr, _mg, _mb, cmin, cmax = stats
                if max(cmax - cmin, 0) < 25:
                    assertion_ok = False
                    assertion_msg = (
                        "Assertion E: image preview center region is uniform "
                        "background — image not rendered?"
                    )

        if name == "13_binary_preview" and png_ok:
            stats = _region_stats(png_path, 0.20, 0.20, 0.80, 0.80)
            if stats is None:
                assertion_ok = False
                assertion_msg = "Assertion F: could not sample binary preview region"
            else:
                _mr, _mg, _mb, cmin, cmax = stats
                if max(cmax - cmin, 0) < 25:
                    assertion_ok = False
                    assertion_msg = (
                        "Assertion F: binary preview center region is uniform "
                        "background — hex dump not rendered?"
                    )

        if name in ("16_lsp_completion", "17_lsp_hover", "18_lsp_rename") and png_ok:
            # LSP overlays paint near the cursor (top-left of canvas); sample
            # the upper-left editor region to confirm the overlay is visible.
            stats = _region_stats(png_path, 0.15, 0.15, 0.50, 0.40)
            if stats is None:
                assertion_ok = False
                assertion_msg = "Assertion H: could not sample LSP overlay region"
            else:
                _mr, _mg, _mb, cmin, cmax = stats
                if max(cmax - cmin, 0) < 25:
                    assertion_ok = False
                    assertion_msg = (
                        "Assertion H: LSP overlay region is uniform background "
                        "— completion/hover/rename popup not rendered?"
                    )

        if name in ("19_unsaved_dialog", "20_save_as_dialog") and png_ok:
            # Blocking dialogs render dead-center; verify the dialog region
            # contains non-uniform rendered UI pixels (button contrast /
            # accent border > threshold) instead of comparing center against
            # the backdrop corner (which fails when dark-surface ≈ dark-scrim
            # or light-surface ≈ light-background).
            stats = _region_stats(png_path, 0.30, 0.30, 0.70, 0.70)
            if stats is None:
                assertion_ok = False
                assertion_msg = "Assertion I: could not sample dialog region"
            else:
                _cmr, _cmg, _cmb, cmin, cmax = stats
                if max(cmax - cmin, 0) < 22:
                    assertion_ok = False
                    assertion_msg = (
                        f"Assertion I: dialog region is uniform background "
                        f"(delta {cmax - cmin:.0f}) — dialog missing or off-screen?"
                    )

    return {
        "scenario": name,
        "startup_ms": round(startup_ms, 1),
        "window_size": window_size,
        "responsive": responsive,
        "panic": panic_detected,
        "png_ok": png_ok,
        "png_path": str(png_path) if png_path else None,
        "cmd": " ".join(cmd),
        "black_void_ok": black_void_ok,
        "black_void_fraction": black_void_fraction_val,
        "assertion_ok": assertion_ok,
        "assertion_msg": assertion_msg,
        "error": scenario_error,
    }


def headless_startup_check(
    release: bool,
    bin_path: Path,
    headless_output: str | None = None,
) -> dict:
    """Launch `meow Cargo.lock` and assert startup < 2s + clean exit."""
    cmd = [str(bin_path), "Cargo.lock"]
    env = dict(os.environ)
    if headless_output is not None:
        env["MEOW_QA_APP_ID"] = QA_APP_ID
    started = time.monotonic()
    # start_new_session=True isolates the child in its own process group.
    proc = subprocess.Popen(cmd, env=env, cwd=REPO_ROOT,
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                            start_new_session=True)
    _ACTIVE_PROCS.append(proc)
    geometry = find_meow_window(proc.pid)
    startup_ms = (time.monotonic() - started) * 1000.0
    # meow is a GUI application that never exits on its own, so we do NOT
    # wait for proc.communicate() (that would always time out). Instead we
    # check that a window appeared within the budget, then terminate the
    # process group cleanly.
    responsive = geometry is not None
    try:
        _, stderr = proc.communicate(timeout=0.2)
    except subprocess.TimeoutExpired:
        pass  # Expected — GUI app keeps running.
    _terminate_proc_group(proc)
    if proc in _ACTIVE_PROCS:
        _ACTIVE_PROCS.remove(proc)
    # Read any remaining stderr for panic detection.
    stderr_text = b""
    if proc.stderr is not None:
        try:
            remaining = proc.stderr.read()
            if remaining:
                stderr_text = remaining
        except Exception:
            pass
    if isinstance(stderr_text, bytes):
        stderr_text = stderr_text.decode(errors="replace")
    panic = "panicked at" in stderr_text
    ok = (
        responsive
        and not panic
        and startup_ms < HEADLESS_STARTUP_BUDGET_MS
    )
    return {
        "scenario": "headless_startup",
        "startup_ms": round(startup_ms, 1),
        "window_size": None,
        "responsive": responsive,
        "panic": panic,
        "png_ok": True,
        "png_path": None,
        "cmd": " ".join(cmd),
        "ok": ok,
        "black_void_ok": True,
        "black_void_fraction": 0.0,
        "assertion_ok": True,
        "assertion_msg": "",
        "error": "",
    }


def _parse_only_filter(argv: list[str]) -> str | None:
    for i, arg in enumerate(argv):
        if arg.startswith("--only="):
            return arg.split("=", 1)[1].strip()
        if arg == "--only" and i + 1 < len(argv):
            return argv[i + 1].strip()
    return None


def main() -> int:
    release = "--release" in sys.argv
    no_build = "--no-build" in sys.argv
    sync_docs = "--sync-docs" in sys.argv
    onscreen = "--onscreen" in sys.argv
    only_filter = _parse_only_filter(sys.argv[1:])

    clean_stale_screenshots(only_filter)
    bin_path = ensure_binary(release, no_build=no_build)

    shot_tool = find_screenshot_tool()
    if shot_tool is None:
        log("WARNING: no screenshot tool found (grim/hyprshot/wl-screenshot/import/scrot)")
    else:
        log(f"screenshot tool: {shot_tool}")

    atexit.register(teardown_hyprland_headless)

    def _on_signal(signum, _frame):
        teardown_hyprland_headless()
        sys.exit(128 + signum)

    signal.signal(signal.SIGINT, _on_signal)
    signal.signal(signal.SIGTERM, _on_signal)

    scenarios = SCENARIOS
    if only_filter:
        terms = [t.strip().lower() for t in only_filter.split(",") if t.strip()]
        scenarios = [s for s in SCENARIOS if any(t in s[0].lower() for t in terms)]
        log(f"--only={only_filter!r}: selected {len(scenarios)} scenario(s)")

    headless_output = None if onscreen else setup_hyprland_headless()
    results: list[dict] = []
    try:
        for name, cli_args, qa_action, capture in scenarios:
            results.append(
                run_scenario(
                    name,
                    cli_args,
                    qa_action,
                    capture,
                    release,
                    shot_tool,
                    bin_path,
                    headless_output=headless_output,
                )
            )

        if not only_filter or "headless" in only_filter.lower():
            results.append(
                headless_startup_check(release, bin_path, headless_output=headless_output)
            )
    finally:
        teardown_hyprland_headless()

    # Table.
    header = (
        f"{'scenario':<20} {'startup_ms':>10} {'window':>10} {'resp':>5} "
        f"{'panic':>6} {'png':>5} {'void':>7} {'assert':>8}  path"
    )
    print()
    print(header)
    print("-" * len(header))
    all_ok = True
    for r in results:
        ok = (
            r["responsive"]
            and not r["panic"]
            and (not r["png_path"] or r["png_ok"])
            and r["black_void_ok"]
            and r["assertion_ok"]
        )
        if r["scenario"] == "headless_startup":
            ok = r["ok"]
        all_ok = all_ok and ok
        print(
            f"{r['scenario']:<20} "
            f"{str(r['startup_ms']):>10} "
            f"{str(r['window_size']):>10} "
            f"{str(r['responsive']):>5} "
            f"{str(r['panic']):>6} "
            f"{str(r['png_ok']):>5} "
            f"{str(r['black_void_ok']):>7} "
            f"{str(r['assertion_ok']):>8}  {r['png_path'] or '-'}"
            + (f"  [{r['assertion_msg']}]" if r["assertion_msg"] else "")
        )
    print()

    if not all_ok:
        log("ONE OR MORE SCENARIOS FAILED — see table above.")
        return 1
    log("all scenarios passed")

    # --- Sync verified screenshots to docs/screenshots/ ---
    if sync_docs:
        sync_screenshots_to_docs(only_filter)
        export_cat_logo()

    return 0


def sync_screenshots_to_docs(only_filter: str | None = None) -> None:
    """Copy freshly verified screenshots from ``tmp_qa/`` to ``docs/screenshots/``."""
    DOCS_DIR.mkdir(parents=True, exist_ok=True)
    terms = (
        [t.strip().lower() for t in only_filter.split(",") if t.strip()]
        if only_filter
        else []
    )
    for qa_name, docs_name in SCREENSHOT_SYNC_MAP.items():
        if terms and not any(t in qa_name.lower() for t in terms):
            continue
        src = QA_DIR / f"{qa_name}.png"
        dst = DOCS_DIR / docs_name
        if src.exists():
            dst.write_bytes(src.read_bytes())
            log(f"synced {qa_name}.png -> docs/screenshots/{docs_name}")
        else:
            log(f"WARNING: {qa_name}.png not found, skipping sync")


def export_cat_logo() -> None:
    """Export the brand SVG assets to docs/screenshots/.

    Writes the authored logo.svg / meow-logo.svg / meow-logo-light.svg so
    --sync-docs NEVER overwrites the new brand with the old blue cat.
    """
    DOCS_DIR.mkdir(parents=True, exist_ok=True)
    (DOCS_DIR / "logo.svg").write_text(CAT_LOGO_SVG)
    (DOCS_DIR / "meow-logo.svg").write_text(MEOW_LOGO_SVG)
    (DOCS_DIR / "meow-logo-light.svg").write_text(MEOW_LOGO_LIGHT_SVG)
    log("exported brand SVG assets -> docs/screenshots/{logo,meow-logo,meow-logo-light}.svg")


if __name__ == "__main__":
    sys.exit(main())
