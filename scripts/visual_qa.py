#!/usr/bin/env python3
"""Hyprland/Wayland native screenshot + health harness for `meow`.

Launches `meow` with an optional ``MEOW_QA_ACTION`` to deterministically reach
each key UI state, captures *only* the meow window via ``grim``, and asserts:

* the process starts quickly and stays responsive (clean ``SIGTERM`` exit),
* zero panics on stderr,
* the captured PNG is non-empty and not a solid blank color.

Intended to be run from the repository root::

    python3 scripts/visual_qa.py          # debug build
    python3 scripts/visual_qa.py --release

Screenshots are written to ``tmp_qa/`` (gitignored).
"""

from __future__ import annotations

import json
import os
import shutil
import signal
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
]

STARTUP_TIMEOUT_S = 4.0
FRAME_SETTLE_S = 3.0
TERM_GRACE_S = 1.5
HEADLESS_STARTUP_BUDGET_MS = 2000


def log(msg: str) -> None:
    print(f"[visual-qa] {msg}", flush=True)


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


def is_solid_color(path: Path) -> bool:
    """True if the image appears to be a single solid color (blank)."""
    try:
        from PIL import Image  # type: ignore
    except ImportError:
        # No PIL: fall back to a size heuristic — a real window capture is
        # much larger than a trivial blank.
        return path.stat().st_size < 512
    try:
        with Image.open(path) as im:
            im = im.convert("RGB")
            # Sample a grid of pixels; a real UI has variety.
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
) -> dict:
    bin_path = RELEASE_BIN if release else DEBUG_BIN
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
    captured = False  # only True when grim actually wrote a fresh frame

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
        if png_path.stat().st_size > 0 and not is_solid_color(png_path):
            png_ok = True
        else:
            log(f"  {name}: PNG empty or solid color ({png_path.stat().st_size} bytes)")

    return {
        "scenario": name,
        "startup_ms": round(startup_ms, 1),
        "window_size": window_size,
        "responsive": responsive,
        "panic": panic_detected,
        "png_ok": png_ok,
        "png_path": str(png_path) if png_path else None,
        "cmd": " ".join(cmd),
    }


def headless_startup_check(release: bool) -> dict:
    """Launch `meow Cargo.lock` and assert startup < 2s + clean exit."""
    bin_path = RELEASE_BIN if release else DEBUG_BIN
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
    }


def main() -> int:
    release = "--release" in sys.argv
    QA_DIR.mkdir(parents=True, exist_ok=True)

    shot_tool = find_screenshot_tool()
    if shot_tool is None:
        log("WARNING: no screenshot tool found (grim/hyprshot/wl-screenshot/import/scrot)")
    else:
        log(f"screenshot tool: {shot_tool}")

    results: list[dict] = []
    for name, cli_args, qa_action, capture in SCENARIOS:
        results.append(run_scenario(name, cli_args, qa_action, capture, release, shot_tool))

    results.append(headless_startup_check(release))

    # Table.
    header = f"{'scenario':<20} {'startup_ms':>10} {'window':>10} {'resp':>5} {'panic':>6} {'png':>5}  path"
    print()
    print(header)
    print("-" * len(header))
    all_ok = True
    for r in results:
        ok = r["responsive"] and not r["panic"] and (not r["png_path"] or r["png_ok"])
        if r["scenario"] == "headless_startup":
            ok = r["ok"]
        all_ok = all_ok and ok
        print(
            f"{r['scenario']:<20} "
            f"{str(r['startup_ms']):>10} "
            f"{str(r['window_size']):>10} "
            f"{str(r['responsive']):>5} "
            f"{str(r['panic']):>6} "
            f"{str(r['png_ok']):>5}  {r['png_path'] or '-'}"
        )
    print()

    if not all_ok:
        log("ONE OR MORE SCENARIOS FAILED — see table above.")
        return 1
    log("all scenarios passed")
    return 0


if __name__ == "__main__":
    sys.exit(main())
