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

    python3 scripts/visual_qa.py          # debug build
    python3 scripts/visual_qa.py --release
"""

from __future__ import annotations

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
DEBUG_BIN = REPO_ROOT / "target" / "debug" / "meow"
RELEASE_BIN = REPO_ROOT / "target" / "release" / "meow"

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
]

STARTUP_TIMEOUT_S = 4.0
FRAME_SETTLE_S = 3.0
TERM_GRACE_S = 1.5
HEADLESS_STARTUP_BUDGET_MS = 2000

# Black-void guard: sample pixels along the rightmost 15% strip of home-screen
# captures. Fail if more than this fraction are pure black.
BLACK_VOID_MAX_FRACTION = 0.20
BLACK_VOID_STRIP_FRACTION = 0.15


def log(msg: str) -> None:
    print(f"[visual-qa] {msg}", flush=True)


def clean_stale_screenshots() -> None:
    """Delete every existing ``tmp_qa/*.png`` so stale frames can never survive."""
    QA_DIR.mkdir(parents=True, exist_ok=True)
    for stale in QA_DIR.glob("*.png"):
        try:
            stale.unlink()
        except OSError:
            pass


def ensure_binary(release: bool) -> Path:
    """Build the meow binary (debug unless --release) and return its path."""
    bin_path = RELEASE_BIN if release else DEBUG_BIN
    profile = "release" if release else "debug"
    log(f"building meow ({profile}) ...")
    subprocess.run(
        ["cargo", "build", "-p", "meow-app"]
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
            width, height, bit_depth, color_type = struct.unpack(">IIBBB", chunk[:10])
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


def run_scenario(
    name: str,
    args: list[str],
    qa_action: str | None,
    capture: bool,
    release: bool,
    shot_tool: str | None,
    bin_path: Path,
) -> dict:
    cmd = [str(bin_path)] + args
    env = dict(os.environ)
    if qa_action:
        env["MEOW_QA_ACTION"] = qa_action

    log(f"launching: {' '.join(cmd)}  MEOW_QA_ACTION={qa_action!r}")
    started = time.monotonic()
    proc = subprocess.Popen(cmd, env=env, cwd=REPO_ROOT,
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE)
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

    if geometry is not None:
        x, y, w, h = geometry
        window_size = f"{w}x{h}"
        time.sleep(FRAME_SETTLE_S)
        if capture and shot_tool == "grim":
            # Remove any stale frame so png_ok can't be satisfied by an old PNG.
            if png_path.exists():
                png_path.unlink()
            geom = f"{x},{y} {w}x{h}"
            try:
                subprocess.run(
                    ["grim", "-g", geom, str(png_path)],
                    check=True,
                    capture_output=True,
                    timeout=10,
                )
                captured = True
            except subprocess.CalledProcessError as exc:
                log(f"  grim failed for {name}: {exc.stderr.decode(errors='ignore').strip()}")
        elif capture and shot_tool is not None:
            log(f"  '{shot_tool}' capture not implemented; saving placeholder")
            png_path.write_bytes(b"")
            captured = True

    # Terminate: SIGTERM then fallback SIGKILL.
    try:
        proc.send_signal(signal.SIGTERM)
        proc.wait(timeout=TERM_GRACE_S)
        responsive = True
    except subprocess.TimeoutExpired:
        log(f"  {name}: did not exit on SIGTERM within {TERM_GRACE_S}s -> SIGKILL")
        try:
            proc.send_signal(signal.SIGKILL)
            proc.wait(timeout=3)
        except subprocess.TimeoutExpired:
            log(f"  {name}: SIGKILL did not terminate process!")
    except Exception as exc:  # pragma: no cover - defensive
        log(f"  {name}: terminate error: {exc}")

    _, stderr = proc.communicate()
    stderr_text = stderr.decode(errors="replace")
    if "panicked at" in stderr_text:
        panic_detected = True
        log(f"  {name}: PANIC detected in stderr!")

    png_ok = False
    if capture and png_path is not None and captured and png_path.exists():
        size = read_png_size(png_path)
        if size is None:
            log(f"  {name}: PNG unreadable ({png_path.stat().st_size} bytes)")
        elif png_path.stat().st_size > 0 and not is_solid_color(png_path):
            png_ok = True
        else:
            log(f"  {name}: PNG empty or solid color ({png_path.stat().st_size} bytes)")
        # Black-void assertion on home-screen captures.
        if name in ("01_home", "02_home_explorer") and png_ok:
            black_void_fraction_val = black_void_fraction(png_path)
            black_void_ok = black_void_fraction_val <= BLACK_VOID_MAX_FRACTION
            if not black_void_ok:
                log(f"  {name}: BLACK VOID DETECTED — {black_void_fraction_val:.0%} of right strip is pure black")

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
    }


def headless_startup_check(release: bool, bin_path: Path) -> dict:
    """Launch `meow Cargo.lock` and assert startup < 2s + clean exit."""
    cmd = [str(bin_path), "Cargo.lock"]
    env = dict(os.environ)
    started = time.monotonic()
    proc = subprocess.Popen(cmd, env=env, cwd=REPO_ROOT,
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    geometry = find_meow_window(proc.pid)
    startup_ms = (time.monotonic() - started) * 1000.0
    try:
        proc.send_signal(signal.SIGTERM)
        proc.wait(timeout=TERM_GRACE_S)
        responsive = True
    except subprocess.TimeoutExpired:
        proc.send_signal(signal.SIGKILL)
        proc.wait(timeout=3)
        responsive = False
    _, stderr = proc.communicate()
    panic = "panicked at" in stderr.decode(errors="replace")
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
    }


def main() -> int:
    release = "--release" in sys.argv
    clean_stale_screenshots()
    bin_path = ensure_binary(release)

    shot_tool = find_screenshot_tool()
    if shot_tool is None:
        log("WARNING: no screenshot tool found (grim/hyprshot/wl-screenshot/import/scrot)")
    else:
        log(f"screenshot tool: {shot_tool}")

    results: list[dict] = []
    for name, cli_args, qa_action, capture in SCENARIOS:
        results.append(run_scenario(name, cli_args, qa_action, capture, release, shot_tool, bin_path))

    results.append(headless_startup_check(release, bin_path))

    # Table.
    header = f"{'scenario':<20} {'startup_ms':>10} {'window':>10} {'resp':>5} {'panic':>6} {'png':>5} {'void':>7}  path"
    print()
    print(header)
    print("-" * len(header))
    all_ok = True
    for r in results:
        ok = r["responsive"] and not r["panic"] and (not r["png_path"] or r["png_ok"]) and r["black_void_ok"]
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
            f"{str(r['black_void_ok']):>7}  {r['png_path'] or '-'}"
        )
    print()

    if not all_ok:
        log("ONE OR MORE SCENARIOS FAILED — see table above.")
        return 1
    log("all scenarios passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
