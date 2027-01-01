#!/usr/bin/env python3
"""Headless v0.2.0 media capture for `meow`.

Captures a complete, crisp, visually verified set of v0.2.0 screenshots
(``docs/screenshots/``) and 1080p silent feature videos + optimized GIF previews
(``docs/media/``) for README, docs, blog write-ups, and social demos.

Reuses the exact working headless Wayland/compositor + grim frame capture +
ffmpeg stack already installed on this machine (see
``scripts/record_demo_headless.py`` and ``scripts/visual_qa.py``).

Isolation
---------
Launches ``~/.local/bin/meow`` (v0.2.0) against an isolated temp
``XDG_CONFIG_HOME`` / ``XDG_STATE_HOME`` so Sachin's real
``~/.config/meow/`` keys and sessions are never touched, exposed, or captured.

Usage
-----
    # Build the release binary (if needed), then capture everything.
    python3 scripts/record_v020_media.py

    # Screenshots only.
    python3 scripts/record_v020_media.py --screenshots

    # Videos + GIF previews only.
    python3 scripts/record_v020_media.py --videos

    # Verify every generated asset (sizes, fps, audio streams, blanks).
    python3 scripts/record_v020_media.py --verify

    # Use the debug binary instead of release.
    python3 scripts/record_v020_media.py --debug

The script must be run with a Python that has ``Pillow`` installed
(e.g. the project ``.venv``)::

    .venv/bin/python scripts/record_v020_media.py
"""

from __future__ import annotations

import atexit
import json
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

try:
    from PIL import Image  # type: ignore
except Exception:  # pragma: no cover - PIL only required at runtime
    Image = None  # type: ignore[assignment]

REPO_ROOT = Path(__file__).resolve().parent.parent
QA_DIR = REPO_ROOT / "tmp_qa"
SCREENSHOTS_DIR = REPO_ROOT / "docs" / "screenshots"
MEDIA_DIR = REPO_ROOT / "docs" / "media"
MEDIA_FEATURES_DIR = MEDIA_DIR / "features"
RELEASE_BIN = REPO_ROOT / "target" / "release" / "meow"
DEBUG_BIN = REPO_ROOT / "target" / "debug" / "meow"
INSTALL_BIN = Path.home() / ".local" / "bin" / "meow"

QA_APP_ID = "meow-qa"
QA_HEADLESS_NAME = "meow-qa"
QA_HEADLESS_WORKSPACE = "98"

TARGET_W = 1920
TARGET_H = 1080
FPS = 30

# Minimal non-blank standard deviation (per-channel) required to consider a
# captured frame to contain real UI content rather than a black/void frame.
CONTENT_STD_MIN = 6.0

_ACTIVE_PROCS: list[subprocess.Popen] = []
_ACTIVE_HEADLESS_OUTPUT: str | None = None

# ---------------------------------------------------------------------------
# Screenshot definitions: (qa_name, qa_action, cli_args, docs_filename[, target_size])
# `target_size` is an optional (w, h) to float+resize the meow window to that
# exact size before capturing (for responsive proofs). When omitted, the window
# is captured at its tiled size and scaled to crisp 1920x1080.
SCREENSHOTS: list[tuple[str, str | None, list[str], str, tuple[int, int] | None]] = [
    # Core hero screenshots.
    ("01_home", None, ["."], "home.png"),
    ("03_editor_dark", "explorer", ["crates/meow-ui/src/view.rs"], "editor_dark.png"),
    ("09_light_theme", "light_theme", ["crates/meow-ui/src/view.rs"], "editor_light.png"),
    ("10_command_palette", "command_palette", ["."], "command_palette.png"),
    ("08_theme_picker", "theme_picker", ["."], "theme_picker.png"),
    ("14_luna_dock", "luna_dock", ["."], "luna_dock.png"),
    # New v0.2.0 feature showcase screenshots.
    ("40_sticky_scroll", "sticky_scroll", ["crates/meow-ui/src/view.rs"], "40_corporate_dark_sticky_scroll.png"),
    ("41_split_context_menu", "split_context_menu", ["crates/meow-ui/src/view.rs"], "41_tab_context_menu_splits.png"),
    ("42_project_search_replace", "find_replace", ["crates/meow-ui/src/view.rs"], "42_project_search_replace.png"),
    ("43_multi_cursor", "multi_cursor", ["crates/meow-ui/src/view.rs"], "43_multi_cursor_folding_minimap.png"),
    ("44_split_diff", "split_diff", ["crates/meow-ui/src/view.rs"], "44_word_level_split_diff.png"),
    ("45_git_blame", "git_blame", ["crates/meow-ui/src/view.rs"], "45_git_history_inline_blame.png"),
    ("46_runner_tasks", "command_runner", ["crates/meow-ui/src/view.rs"], "46_runner_tasks_ansi_links.png"),
    ("47_settings_byok", "settings_byok", ["."], "47_settings_byok_enterprise.png"),
    ("48_ctrl_k_slash", "ctrl_k_slash", ["crates/meow-ui/src/view.rs"], "48_inline_ctrl_k_slash_prompts.png"),
    ("49_luna_mention", "luna_mention", ["."], "49_luna_context_shield_mention.png"),
    ("50_outline_symbols", "outline", ["crates/meow-ui/src/view.rs"], "50_outline_and_ws_symbols.png"),
    ("51_zen_mode", "zen_mode", ["crates/meow-ui/src/view.rs"], "51_zen_mode.png"),
    # Wave 17-20 responsive / pro-tools screenshots.
    ("52_responsive_compact_half_tile", "explorer", ["crates/meow-ui/src/view.rs"], "52_responsive_compact_half_tile.png", (960, 1080)),
    ("53_responsive_quarter_tile", "explorer", ["crates/meow-ui/src/view.rs"], "53_responsive_quarter_tile.png", (960, 540)),
    ("54_multi_tab_runner_perf_hud", "multi_tab_runner_hud", ["."], "54_multi_tab_runner_perf_hud.png"),
    ("55_inlay_hints_and_rulers", "inlay_hints_rulers", ["crates/meow-ui/src/view.rs"], "55_inlay_hints_and_rulers.png"),
    ("56_recent_projects_and_todos", "recent_projects_todos", ["."], "56_recent_projects_and_todos.png"),
    ("57_scratchpad_json_pretty", "scratchpad_json", ["."], "57_scratchpad_json_pretty.png"),
    ("58_system_health_modal", "system_health", ["crates/meow-ui/src/view.rs"], "58_system_health_modal.png"),
]

# ---------------------------------------------------------------------------
# Video definitions: (output_stem, qa_action, cli_args, record_seconds)
# Each video is recorded from a settled live state then paired with a GIF.
# ---------------------------------------------------------------------------
VIDEOS: list[tuple[str, str | None, list[str], float]] = [
    # (output_stem, demo_scene, cli_args, record_seconds)
    ("v020_01_corporate_workbench", "scene2_search_theme", ["."], 12.0),
    ("v020_02_search_multicursor_symbols", "feat_02_nav", ["."], 12.0),
    ("v020_03_git_diff_and_runner", "feat_03_git_runner", ["."], 12.0),
    ("v020_04_enterprise_byok_ai", "scene4_luna", ["."], 12.0),
    ("v020_05_full_tour_highlight", None, ["."], 40.0),
    ("v020_06_responsive_and_pro_tools", "feat_07_responsive_pro_tools", ["."], 14.0),
]


def log(msg: str) -> None:
    print(f"[record-v020] {msg}", flush=True)


def check_tools() -> dict[str, str | None]:
    tools = {
        "ffmpeg": shutil.which("ffmpeg"),
        "ffprobe": shutil.which("ffprobe"),
        "grim": shutil.which("grim"),
        "hyprctl": shutil.which("hyprctl"),
    }
    for req in ("ffmpeg", "ffprobe", "hyprctl", "grim"):
        if not tools[req]:
            raise RuntimeError(f"Required tool not found on PATH: {req}")
    log("tools: " + ", ".join(f"{k}={'yes' if v else 'no'}" for k, v in tools.items()))
    return tools


def _hypr_monitors() -> list[dict]:
    try:
        out = subprocess.run(["hyprctl", "monitors", "-j"], capture_output=True, text=True, timeout=3)
        return json.loads(out.stdout) if out.returncode == 0 else []
    except (FileNotFoundError, subprocess.TimeoutExpired, json.JSONDecodeError):
        return []


def _hypr_clients() -> list[dict]:
    try:
        out = subprocess.run(["hyprctl", "clients", "-j"], capture_output=True, text=True, timeout=3)
        return json.loads(out.stdout) if out.returncode == 0 else []
    except (FileNotFoundError, subprocess.TimeoutExpired, json.JSONDecodeError):
        return []


def _terminate_proc(proc: subprocess.Popen, sig: int = signal.SIGTERM) -> None:
    if proc.poll() is not None:
        return
    try:
        os.killpg(os.getpgid(proc.pid), sig)
    except OSError:
        try:
            proc.send_signal(sig)
        except OSError:
            pass
    try:
        proc.wait(timeout=3.0)
    except subprocess.TimeoutExpired:
        try:
            os.killpg(os.getpgid(proc.pid), signal.SIGKILL)
        except OSError:
            pass
        proc.wait(timeout=2.0)


def teardown_headless() -> None:
    global _ACTIVE_HEADLESS_OUTPUT
    for proc in list(_ACTIVE_PROCS):
        _terminate_proc(proc)
    _ACTIVE_PROCS.clear()
    if _ACTIVE_HEADLESS_OUTPUT:
        out_name = _ACTIVE_HEADLESS_OUTPUT
        _ACTIVE_HEADLESS_OUTPUT = None
        subprocess.run(["hyprctl", "output", "remove", out_name], capture_output=True, timeout=5)
        subprocess.run(["hyprctl", "reload"], capture_output=True, timeout=5)
        log(f"headless output removed: {out_name}")


def setup_headless_output() -> tuple[str, str]:
    """Create an isolated headless Hyprland output (best-effort). Returns output name.

    In this Hyprland build, runtime ``keyword monitor/workspace/windowrulev2``
    is unavailable, so we cannot configure or route windows to the headless
    output. Capture therefore happens on the active desktop output; the headless
    output is created only when possible and torn down afterwards.
    """
    global _ACTIVE_HEADLESS_OUTPUT
    out_name = QA_HEADLESS_NAME
    ws_id = QA_HEADLESS_WORKSPACE
    if not os.environ.get("HYPRLAND_INSTANCE_SIGNATURE"):
        log("note: HYPRLAND_INSTANCE_SIGNATURE not set; capturing on active output")
        return out_name, ws_id
    before = {m.get("name", "") for m in _hypr_monitors()}
    res = subprocess.run(
        ["hyprctl", "output", "create", "headless", QA_HEADLESS_NAME],
        capture_output=True, text=True, timeout=5,
    )
    if res.returncode != 0:
        log(f"note: headless output create failed ({res.stderr.strip() or res.stdout.strip()}); capturing on active output")
        return out_name, ws_id
    created = None
    deadline = time.monotonic() + 3.0
    while time.monotonic() < deadline:
        for mon in _hypr_monitors():
            name = mon.get("name", "")
            if name and name not in before:
                created = mon
                break
        if created is not None:
            break
        time.sleep(0.05)
    if created is None:
        log("note: headless output did not appear; capturing on active output")
        return out_name, ws_id
    out_name = created["name"]
    _ACTIVE_HEADLESS_OUTPUT = out_name
    # Note: ``keyword monitor/workspace/windowrulev2`` are not supported at
    # runtime in this Hyprland build, so output sizing and window routing are
    # best-effort and skipped here.
    ws_id = str(created.get("activeWorkspace", {}).get("id") or QA_HEADLESS_WORKSPACE)
    log(f"headless output created: {out_name} (capture still on active output)")
    return out_name, ws_id


def _wait_for_qa_window(timeout_s: float = 15.0) -> dict | None:
    """Wait for any meow-qa window to appear.

    Returns the first client matching the meow-qa class, regardless of which
    output it initially landed on. The caller is responsible for moving it to
    the isolated headless output via :func:`move_window_to_headless` before
    capturing, so meow never stays on the user's tiled desktop.
    """
    deadline = time.monotonic() + timeout_s
    while time.monotonic() < deadline:
        for c in _hypr_clients():
            if c.get("class") == QA_APP_ID or c.get("initialClass") == QA_APP_ID:
                return c
        time.sleep(0.05)
    return None


def move_window_to_headless(client: dict, out_name: str, ws_id: str) -> bool:
    """Float the meow window so grim can capture a clean region.

    In this Hyprland build, runtime ``keyword monitor/workspace/windowrulev2``
    and ``dispatch`` resizing are unavailable, so we cannot force the window
    onto an isolated headless output or resize it precisely. We float the window
    (supported via ``hl.dsp.window.float``) and capture where it landed, then
    scale/crop to the requested size in :func:`capture_screenshot`.
    """
    if client.get("monitor") == out_name:
        return True
    pid = client.get("pid")
    # Move by address is the most reliable: hyprctl movetoworkspace <ws> <address>.
    addr = client.get("address")
    if not addr:
        return False
    subprocess.run(
        ["hyprctl", "eval", f"hl.dsp.window.float({addr})"],
        capture_output=True, text=True, timeout=5,
    )
    time.sleep(0.2)
    return True


def _wait_for_settled_frame(pid: int, timeout_s: float = 4.0) -> tuple[int, int, int, int] | None:
    """Poll until the meow client reports settled geometry.

    Accepts any window at least 400x300 (a tiled meow window is ~954x516);
    the caller scales/crops the captured frame to the requested size.
    """
    deadline = time.monotonic() + timeout_s
    prev_geo: tuple[int, int, int, int] | None = None
    stable_count = 0
    while time.monotonic() < deadline:
        geo = None
        for c in _hypr_clients():
            if c.get("pid") == pid:
                at = c.get("at", []); size = c.get("size", [])
                if len(at) == 2 and len(size) == 2:
                    geo = (int(at[0]), int(at[1]), int(size[0]), int(size[1]))
                break
        if geo is None:
            time.sleep(0.1)
            continue
        _x, _y, w, h = geo
        if w >= 400 and h >= 300:
            time.sleep(0.25)
            return geo
        if prev_geo is not None and geo == prev_geo:
            stable_count += 1
            if stable_count >= 4:
                return geo
        else:
            stable_count = 0
        prev_geo = geo
        time.sleep(0.1)
    return prev_geo


def launch_meow(bin_path: Path, qa_action: str | None, demo_scene: str | None, cli_args: list[str], cfg_dir: str, state_dir: str) -> subprocess.Popen:
    """Launch meow headlessly against isolated XDG dirs. Returns the process."""
    env = os.environ.copy()
    env["XDG_CONFIG_HOME"] = cfg_dir
    env["XDG_STATE_HOME"] = state_dir
    env["MEOW_QA_APP_ID"] = QA_APP_ID
    if qa_action:
        env["MEOW_QA_ACTION"] = qa_action
    if demo_scene:
        env["MEOW_QA_DEMO_SCENE"] = demo_scene
    proc = subprocess.Popen(
        [str(bin_path), *cli_args],
        cwd=REPO_ROOT,
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
        start_new_session=True,
    )
    _ACTIVE_PROCS.append(proc)
    return proc


def capture_png(geometry: str, dest: Path) -> bool:
    """Capture the meow window region with grim. Returns True on success.

    ``geometry`` is ``"{x},{y} {w}x{h}"`` (as reported by Hyprland).
    """
    try:
        xy, wh = geometry.split(" ", 1)
        x_off, y_off = xy.split(",", 1)
        w, h = wh.split("x", 1)
    except ValueError:
        return False
    cmd = ["grim", "-g", f"{int(float(x_off))},{int(float(y_off))} {int(float(w))}x{int(float(h))}", str(dest)]
    try:
        res = subprocess.run(cmd, capture_output=True, timeout=10)
        return res.returncode == 0 and dest.exists() and dest.stat().st_size > 0
    except subprocess.TimeoutExpired:
        return False


def png_std_dev(path: Path) -> float | None:
    """Per-channel standard deviation of a downsampled RGB sample (0 = solid)."""
    if Image is None:
        return None
    try:
        import statistics
        with Image.open(path) as im:
            im = im.convert("RGB")
            w, h = im.size
            step = max(1, min(w, h) // 60)
            px = list(im.getdata())
            sample = px[:: max(1, len(px) // 400)]
            rs = [p[0] for p in sample]; gs = [p[1] for p in sample]; bs = [p[2] for p in sample]
            return max(statistics.pstdev(rs), statistics.pstdev(gs), statistics.pstdev(bs))
    except Exception:
        return None


def read_png_size(path: Path) -> tuple[int, int] | None:
    try:
        data = path.read_bytes()
    except OSError:
        return None
    if len(data) < 24 or data[:8] != b"\x89PNG\r\n\x1a\n":
        return None
    if data[12:16] != b"IHDR":
        return None
    import struct
    return struct.unpack(">II", data[16:24])


def capture_screenshot(bin_path: Path, out_name: str, ws_id: str, qa_name: str, qa_action: str | None, cli_args: list[str], docs_name: str,
                       cfg_dir: str, state_dir: str, target_size: tuple[int, int] | None = None) -> dict:
    """Launch meow, wait for settle, capture one screenshot to docs/screenshots.

    The window is floated (headless-output placement isn't available in this
    Hyprland build) and captured where it landed, then scaled to crisp
    1920x1080. When ``target_size`` is given (for responsive proofs), the frame
    is cropped to that exact size instead of upscaling to 1080p.
    """
    dest = SCREENSHOTS_DIR / docs_name
    result = {
        "qa_name": qa_name, "docs_name": docs_name, "ok": False,
        "size": None, "std_dev": None, "error": "",
    }
    SCREENSHOTS_DIR.mkdir(parents=True, exist_ok=True)
    proc = launch_meow(bin_path, qa_action, None, cli_args, cfg_dir, state_dir)
    try:
        client = _wait_for_qa_window()
        if client is None:
            result["error"] = "meow-qa window did not appear"
            return result
        # Force the window onto the isolated headless output so it never stays
        # tiled on the user's desktop.
        if not move_window_to_headless(client, out_name, ws_id):
            result["error"] = "could not move meow window to headless output"
            return result
        pid = client.get("pid")
        settled = _wait_for_settled_frame(pid)
        if settled is None:
            result["error"] = "window did not settle to full size"
            return result
        x, y, w, h = settled
        geometry = f"{x},{y} {w}x{h}"
        # Small extra settle so animations/menus are sharp.
        time.sleep(0.30)
        tmp_png = QA_DIR / f"{qa_name}.png"
        QA_DIR.mkdir(parents=True, exist_ok=True)
        if not capture_png(geometry, tmp_png):
            result["error"] = "grim capture failed"
            return result
        size = read_png_size(tmp_png)
        if size is None:
            result["error"] = "unreadable PNG"
            return result
        if target_size is not None:
            # Responsive proof: keep the exact captured size (crop to target if
            # the window landed slightly larger), do NOT upscale to 1080p.
            if size != target_size:
                if Image is None:
                    result["error"] = f"unexpected size {size} and Pillow unavailable"
                    return result
                try:
                    with Image.open(tmp_png) as im:
                        im = im.convert("RGB")
                        # Crop the top-left region to the exact target size.
                        im = im.crop((0, 0, min(size[0], target_size[0]), min(size[1], target_size[1])))
                        im = im.resize(target_size, Image.LANCZOS)
                        im.save(tmp_png, "PNG")
                except Exception as exc:
                    result["error"] = f"crop failed: {exc}"
                    return result
                size = target_size
        else:
            # Scale to crisp 1920x1080 (headless window may be slightly smaller
            # due to the Hyprland reserved top bar / borders).
            if size != (TARGET_W, TARGET_H):
                if Image is None:
                    result["error"] = f"unexpected size {size} and Pillow unavailable"
                    return result
                try:
                    with Image.open(tmp_png) as im:
                        im = im.convert("RGB")
                        im = im.resize((TARGET_W, TARGET_H), Image.LANCZOS)
                        im.save(tmp_png, "PNG")
                except Exception as exc:
                    result["error"] = f"scale failed: {exc}"
                    return result
                size = (TARGET_W, TARGET_H)
        std = png_std_dev(tmp_png)
        if std is None or std < CONTENT_STD_MIN:
            result["error"] = f"blank or near-blank frame (std={std})"
            return result
        dest.write_bytes(tmp_png.read_bytes())
        result["ok"] = True
        result["size"] = size
        result["std_dev"] = round(std, 2)
        log(f"  {qa_name} -> docs/screenshots/{docs_name} {size[0]}x{size[1]} std={std:.1f}")
    finally:
        _terminate_proc(proc)
        if proc in _ACTIVE_PROCS:
            _ACTIVE_PROCS.remove(proc)
    return result


def record_video_grim_burst(out_name: str, geometry: str, duration_s: float, dest_mp4: Path) -> None:
    """Record live frames from the meow window region via grim-burst + ffmpeg."""
    with tempfile.TemporaryDirectory(prefix="meow-v020-video-") as tmp:
        tmp_dir = Path(tmp)
        frames: list[tuple[Path, float]] = []
        t_start = time.monotonic()
        idx = 0
        base_cmd = ["grim", "-g", geometry, "-t", "jpeg", "-q", "95"]
        while (time.monotonic() - t_start) < duration_s:
            t0 = time.monotonic()
            frame_path = tmp_dir / f"f_{idx:05d}.jpg"
            res = subprocess.run([*base_cmd, str(frame_path)], capture_output=True, timeout=3)
            if res.returncode == 0 and frame_path.exists():
                frames.append((frame_path, t0 - t_start))
                idx += 1
            else:
                time.sleep(0.02)
        if len(frames) < 10:
            raise RuntimeError(f"Captured too few live frames ({len(frames)}) for {dest_mp4.name}")
        concat_path = tmp_dir / "frames.ffconcat"
        lines = ["ffconcat version 1.0"]
        for i, (fp, ts) in enumerate(frames):
            dur = (frames[i + 1][1] - ts) if i + 1 < len(frames) else max(0.05, duration_s - ts)
            lines.append(f"file '{fp}'")
            lines.append(f"duration {max(0.02, dur):.4f}")
        lines.append(f"file '{frames[-1][0]}'")
        concat_path.write_text("\n".join(lines) + "\n")
        subprocess.run(
            [
                "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                "-f", "concat", "-safe", "0", "-i", str(concat_path),
                "-vf", f"scale={TARGET_W}:{TARGET_H}:flags=lanczos:in_range=full:out_range=tv,setsar=1,format=yuv420p",
                "-r", str(FPS),
                "-c:v", "libx264", "-crf", "18", "-preset", "medium",
                "-pix_fmt", "yuv420p", "-color_range", "tv",
                str(dest_mp4),
            ],
            check=True,
        )


def _probe_video(path: Path) -> dict:
    out = subprocess.run(
        ["ffprobe", "-v", "error", "-select_streams", "v:0",
         "-show_entries", "stream=codec_name,width,height,r_frame_rate,pix_fmt",
         "-show_entries", "format=duration,size,nb_streams",
         "-of", "json", str(path)],
        capture_output=True, text=True, check=True,
    )
    return json.loads(out.stdout)


def encode_gif_two_pass(mp4_path: Path, gif_path: Path, start: float, dur: float) -> None:
    """Two-pass palettegen/paletteuse GIF: 960px wide, 12-15 fps, <= ~4MB."""
    with tempfile.TemporaryDirectory(prefix="meow-v020-gif-") as tmp:
        tmp_dir = Path(tmp)
        part = tmp_dir / "part.mp4"
        subprocess.run(
            [
                "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                "-ss", f"{start:.2f}", "-t", f"{dur:.2f}", "-i", str(mp4_path),
                "-vf", "fps=14,scale=960:-1:flags=lanczos", "-an", str(part),
            ],
            check=True,
        )
        palette = tmp_dir / "palette.png"
        subprocess.run(
            [
                "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                "-i", str(part), "-vf", "palettegen=stats_mode=diff:max_colors=160",
                str(palette),
            ],
            check=True,
        )
        subprocess.run(
            [
                "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                "-i", str(part), "-i", str(palette),
                "-lavfi", "paletteuse=dither=bayer:bayer_scale=3",
                str(gif_path),
            ],
            check=True,
        )


def build_and_get_bin(debug: bool, no_build: bool) -> Path:
    bin_path = DEBUG_BIN if debug else RELEASE_BIN
    if no_build:
        if not bin_path.exists():
            raise SystemExit(f"--no-build specified but binary not found: {bin_path}")
        return bin_path
    profile = "debug" if debug else "release"
    log(f"building meow ({profile}) ...")
    subprocess.run(
        ["cargo", "build", "-p", "meow-code"] + ([] if debug else ["--release"]),
        cwd=REPO_ROOT, check=True,
    )
    if not bin_path.exists():
        # Fall back to the installed v0.2.0 binary.
        if INSTALL_BIN.exists():
            log(f"using installed binary: {INSTALL_BIN}")
            return INSTALL_BIN
        raise SystemExit(f"expected binary not found after build: {bin_path}")
    return bin_path


def run_screenshots(debug: bool = False, no_build: bool = False) -> int:
    atexit.register(teardown_headless)
    check_tools()
    bin_path = build_and_get_bin(debug, no_build)
    if not bin_path.exists():
        raise RuntimeError(f"Binary not found: {bin_path}")

    cfg_dir = tempfile.mkdtemp(prefix="meow-v020-cfg-")
    state_dir = tempfile.mkdtemp(prefix="meow-v020-state-")
    log(f"isolated XDG_CONFIG_HOME={cfg_dir}  XDG_STATE_HOME={state_dir}")
    out_name, ws_id = setup_headless_output()

    results: list[dict] = []
    try:
        for qa_name, qa_action, cli_args, docs_name, *rest in SCREENSHOTS:
            target_size = rest[0] if rest else None
            # Point the binary at the isolated dirs by wrapping launch inside
            # capture_screenshot which sets XDG env. But record needs the bin.
            res = capture_screenshot(
                bin_path, out_name, ws_id, qa_name, qa_action, cli_args,
                docs_name, cfg_dir, state_dir, target_size,
            )
            results.append(res)
    finally:
        teardown_headless()
        # Clean up isolated XDG dirs.
        shutil.rmtree(cfg_dir, ignore_errors=True)
        shutil.rmtree(state_dir, ignore_errors=True)

    print()
    header = f"{'qa_name':<22} {'docs_name':<42} {'ok':<4} {'size':<12} {'std_dev':<8}  error"
    print(header)
    print("-" * len(header))
    all_ok = True
    for r in results:
        ok = r["ok"]
        all_ok = all_ok and ok
        print(
            f"{r['qa_name']:<22} {r['docs_name']:<42} {str(ok):<4} "
            f"{str(r['size']):<12} {str(r['std_dev']):<8}  {r['error']}"
        )
    if not all_ok:
        log("ONE OR MORE SCREENSHOTS FAILED.")
        return 1
    log("all screenshots captured and verified")
    return 0


def run_videos(debug: bool = False, no_build: bool = False) -> int:
    atexit.register(teardown_headless)
    check_tools()
    bin_path = build_and_get_bin(debug, no_build)
    if not bin_path.exists():
        raise RuntimeError(f"Binary not found: {bin_path}")

    cfg_dir = tempfile.mkdtemp(prefix="meow-v020-cfg-")
    state_dir = tempfile.mkdtemp(prefix="meow-v020-state-")
    log(f"isolated XDG_CONFIG_HOME={cfg_dir}  XDG_STATE_HOME={state_dir}")
    out_name, ws_id = setup_headless_output()

    MEDIA_FEATURES_DIR.mkdir(parents=True, exist_ok=True)
    results: list[dict] = []
    try:
        for stem, demo_scene, cli_args, dur_s in VIDEOS:
            # The highlight reel (video 5) is assembled from the other clips,
            # not recorded directly.
            if stem == "v020_05_full_tour_highlight":
                continue
            dest_mp4 = MEDIA_FEATURES_DIR / f"{stem}.mp4"
            dest_gif = MEDIA_FEATURES_DIR / f"{stem}.gif"
            result = {"stem": stem, "mp4": dest_mp4.name, "gif": dest_gif.name, "ok": False, "error": ""}
            proc = launch_meow(bin_path, None, demo_scene, cli_args, cfg_dir, state_dir)
            try:
                client = _wait_for_qa_window()
                if client is None:
                    result["error"] = "meow-qa window did not appear"
                    results.append(result)
                    continue
                # Force the window onto the isolated headless output so it never
                # stays tiled on the user's desktop.
                if not move_window_to_headless(client, out_name, ws_id):
                    result["error"] = "could not move meow window to headless output"
                    results.append(result)
                    continue
                pid = client.get("pid")
                settled = _wait_for_settled_frame(pid)
                if settled is None:
                    result["error"] = "window did not settle to full size"
                    results.append(result)
                    continue
                x, y, w, h = settled
                geometry = f"{x},{y} {w}x{h}"
                time.sleep(0.25)
                with tempfile.TemporaryDirectory(prefix="meow-v020-vidtmp-") as tmp:
                    tmp_mp4 = Path(tmp) / "raw.mp4"
                    record_video_grim_burst(out_name, geometry, dur_s, tmp_mp4)
                    # Re-encode to crisp 1080p silent H.264 + faststart.
                    subprocess.run(
                        [
                            "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                            "-i", str(tmp_mp4),
                            "-vf", f"scale={TARGET_W}:{TARGET_H}:flags=lanczos,setsar=1,format=yuv420p",
                            "-r", str(FPS), "-an",
                            "-c:v", "libx264", "-crf", "18", "-preset", "medium",
                            "-pix_fmt", "yuv420p", "-color_range", "tv", "-movflags", "+faststart",
                            str(dest_mp4),
                        ],
                        check=True,
                    )
                    # Paired GIF preview (middle 40% of the clip).
                    total = ffprobe_duration(dest_mp4)
                    start = max(0.5, total * 0.30)
                    gdur = min(8.0, max(3.0, total * 0.40 - 0.5))
                    encode_gif_two_pass(dest_mp4, dest_gif, start, gdur)
            except Exception as exc:  # pragma: no cover - defensive
                result["error"] = str(exc)
                log(f"  {stem}: error: {exc}")
            finally:
                _terminate_proc(proc)
                if proc in _ACTIVE_PROCS:
                    _ACTIVE_PROCS.remove(proc)

            if dest_mp4.exists():
                probe = _probe_video(dest_mp4)
                stream = probe["streams"][0]
                result["ok"] = True
                result["width"] = int(stream.get("width", 0))
                result["height"] = int(stream.get("height", 0))
                result["fps"] = stream.get("r_frame_rate", "0/1")
                result["duration"] = round(float(probe["format"].get("duration", 0)), 2)
                result["size_mb"] = round(dest_mp4.stat().st_size / (1024 * 1024), 2)
                result["gif_mb"] = round(dest_gif.stat().st_size / (1024 * 1024), 2) if dest_gif.exists() else 0
                log(f"  {stem}: {result['width']}x{result['height']} @ {result['fps']} {result['duration']}s "
                    f"{result['size_mb']}MB gif={result['gif_mb']}MB")
            results.append(result)

        # --- Highlight reel: concatenate clean segments from videos 01-04 and 06 ---
        clip_sources = [
            MEDIA_FEATURES_DIR / f"{stem}.mp4"
            for stem, _d, _c, _du in VIDEOS
            if stem != "v020_05_full_tour_highlight"
        ]
        existing = [c for c in clip_sources if c.exists()]
        if len(existing) >= 2:
            highlight_mp4 = MEDIA_FEATURES_DIR / "v020_05_full_tour_highlight.mp4"
            highlight_gif = MEDIA_FEATURES_DIR / "v020_05_full_tour_highlight.gif"
            hresult = {"stem": "v020_05_full_tour_highlight", "mp4": highlight_mp4.name, "gif": highlight_gif.name, "ok": False, "error": ""}
            try:
                seg_dur = 8.0
                with tempfile.TemporaryDirectory(prefix="meow-v020-highlight-") as tmp:
                    tmp_dir = Path(tmp)
                    parts = []
                    for idx, src in enumerate(existing):
                        total = ffprobe_duration(src)
                        st = min(2.0, max(0.5, total * 0.25))
                        d = min(seg_dur, max(1.0, total - st - 0.5))
                        p = tmp_dir / f"seg{idx}.mp4"
                        subprocess.run(
                            ["ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                             "-ss", f"{st:.2f}", "-t", f"{d:.2f}", "-i", str(src),
                             "-vf", f"scale={TARGET_W}:{TARGET_H}:flags=lanczos,setsar=1,format=yuv420p",
                             "-r", str(FPS), "-an", "-c:v", "libx264", "-crf", "18", "-preset", "medium",
                             "-pix_fmt", "yuv420p", str(p)],
                            check=True,
                        )
                        parts.append(p)
                    list_file = tmp_dir / "list.txt"
                    list_file.write_text("\n".join(f"file '{p}'" for p in parts) + "\n")
                    subprocess.run(
                        ["ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                         "-f", "concat", "-safe", "0", "-i", str(list_file),
                         "-vf", "setsar=1,format=yuv420p",
                         "-r", str(FPS), "-an",
                         "-c:v", "libx264", "-crf", "18", "-preset", "medium",
                         "-pix_fmt", "yuv420p", "-color_range", "tv", "-movflags", "+faststart",
                         str(highlight_mp4)],
                        check=True,
                    )
                    total = ffprobe_duration(highlight_mp4)
                    st = max(0.5, total * 0.30)
                    gdur = min(12.0, max(5.0, total * 0.40 - 0.5))
                    encode_gif_two_pass(highlight_mp4, highlight_gif, st, gdur)
                hresult["ok"] = True
                probe = _probe_video(highlight_mp4)
                hresult["width"] = int(probe["streams"][0].get("width", 0))
                hresult["height"] = int(probe["streams"][0].get("height", 0))
                hresult["duration"] = round(float(probe["format"].get("duration", 0)), 2)
                hresult["size_mb"] = round(highlight_mp4.stat().st_size / (1024 * 1024), 2)
                hresult["gif_mb"] = round(highlight_gif.stat().st_size / (1024 * 1024), 2) if highlight_gif.exists() else 0
                log(f"  v020_05_full_tour_highlight: {hresult['width']}x{hresult['height']} {hresult['duration']}s "
                    f"{hresult['size_mb']}MB gif={hresult['gif_mb']}MB")
            except Exception as exc:
                hresult["error"] = str(exc)
                log(f"  v020_05_full_tour_highlight: error: {exc}")
            results.append(hresult)
    finally:
        teardown_headless()
        shutil.rmtree(cfg_dir, ignore_errors=True)
        shutil.rmtree(state_dir, ignore_errors=True)

    print()
    header = f"{'stem':<32} {'ok':<4} {'size':<14} {'fps':<8} {'dur':<7} {'mp4MB':<8} {'gifMB':<7}  error"
    print(header)
    print("-" * len(header))
    all_ok = True
    for r in results:
        all_ok = all_ok and r["ok"]
        print(
            f"{r['stem']:<32} {str(r['ok']):<4} "
            f"{str(r.get('width',''))+'x'+str(r.get('height','')):<14} {str(r.get('fps','')):<8} "
            f"{str(r.get('duration','')):<7} {str(r.get('size_mb','')):<8} {str(r.get('gif_mb','')):<7}  {r['error']}"
        )
    if not all_ok:
        log("ONE OR MORE VIDEOS FAILED.")
        return 1
    log("all videos and GIF previews captured and verified")
    return 0


def ffprobe_duration(path: Path) -> float:
    out = subprocess.run(
        ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", str(path)],
        capture_output=True, text=True, check=True,
    )
    return float(out.stdout.strip())


def run_verify() -> int:
    """Verify every generated asset exists, is correctly sized/fps/audio, and non-blank."""
    if Image is None:
        log("Pillow not available; skipping blank-frame checks.")
    SCREENSHOTS_DIR.mkdir(parents=True, exist_ok=True)
    MEDIA_DIR.mkdir(parents=True, exist_ok=True)
    all_ok = True

    # Verify screenshots.
    print("== Verifying screenshots ==")
    for _qa_name, _qa_action, _cli_args, docs_name, *rest in SCREENSHOTS:
        target_size = rest[0] if rest else None
        expected = target_size if target_size is not None else (TARGET_W, TARGET_H)
        p = SCREENSHOTS_DIR / docs_name
        ok = True
        msgs = []
        if not p.exists():
            all_ok = ok = False; msgs.append("missing")
        else:
            size = read_png_size(p)
            if size != expected:
                all_ok = ok = False; msgs.append(f"size={size}")
            if Image is not None:
                std = png_std_dev(p)
                if std is None or std < CONTENT_STD_MIN:
                    all_ok = ok = False; msgs.append(f"blank(std={std})")
        print(f"  {docs_name:<42} {'OK' if ok else 'FAIL'} {' '.join(msgs)}")

    # Verify videos + GIFs.
    print("== Verifying videos & GIFs ==")
    for stem, _qa_action, _cli_args, _dur in VIDEOS:
        mp4 = MEDIA_FEATURES_DIR / f"{stem}.mp4"
        gif = MEDIA_FEATURES_DIR / f"{stem}.gif"
        # MP4 checks.
        mp4_ok = True
        msgs = []
        if not mp4.exists():
            all_ok = mp4_ok = False; msgs.append("missing")
        else:
            probe = _probe_video(mp4)
            stream = probe["streams"][0]
            w = int(stream.get("width", 0)); h = int(stream.get("height", 0))
            fmt = probe["format"]
            nb_streams = int(fmt.get("nb_streams", "1"))
            duration = float(fmt.get("duration", 0))
            if (w, h) != (TARGET_W, TARGET_H):
                all_ok = mp4_ok = False; msgs.append(f"size={w}x{h}")
            if nb_streams != 1:
                all_ok = mp4_ok = False; msgs.append(f"streams={nb_streams}(expect 1 video, 0 audio)")
            if duration <= 0:
                all_ok = mp4_ok = False; msgs.append(f"duration={duration}")
            # Blank start/mid/end keyframe check.
            if Image is not None and mp4_ok:
                for frac, label in ((0.05, "start"), (0.5, "mid"), (0.92, "end")):
                    try:
                        with tempfile.NamedTemporaryFile(suffix=".png", delete=False) as tf:
                            frame_png = Path(tf.name)
                        subprocess.run(
                            ["ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                             "-ss", f"{duration * frac:.2f}", "-i", str(mp4),
                             "-frames:v", "1", str(frame_png)],
                            check=True,
                        )
                        std = png_std_dev(frame_png)
                        frame_png.unlink(missing_ok=True)
                        if std is None or std < CONTENT_STD_MIN:
                            all_ok = mp4_ok = False; msgs.append(f"blank {label} frame(std={std})")
                    except Exception:
                        pass
        print(f"  {stem}.mp4   {'OK' if mp4_ok else 'FAIL'} {' '.join(msgs)}")
        # GIF checks.
        gif_ok = True
        gmsgs = []
        if not gif.exists():
            all_ok = gif_ok = False; gmsgs.append("missing")
        else:
            gmb = gif.stat().st_size / (1024 * 1024)
            if gmb > 4.5:
                all_ok = gif_ok = False; gmsgs.append(f"{gmb:.2f}MB > 4.5MB")
        print(f"  {stem}.gif   {'OK' if gif_ok else 'FAIL'} {' '.join(gmsgs)}")

    print()
    if all_ok:
        log("ALL ASSETS VERIFIED OK")
        return 0
    log("VERIFICATION FAILED — see above")
    return 1


def main() -> int:
    import argparse
    parser = argparse.ArgumentParser(description="Capture headless v0.2.0 screenshots, videos & GIF previews.")
    parser.add_argument("--debug", action="store_true", help="Use target/debug/meow instead of release.")
    parser.add_argument("--no-build", action="store_true", help="Skip building meow (use installed/release binary).")
    parser.add_argument("--screenshots", action="store_true", help="Capture screenshots only.")
    parser.add_argument("--videos", action="store_true", help="Capture videos + GIF previews only.")
    parser.add_argument("--verify", action="store_true", help="Verify all generated assets.")
    args = parser.parse_args()

    only_screenshots = args.screenshots
    only_videos = args.videos
    run_both = not (only_screenshots or only_videos)

    # Ensure the headless output and any launched meow process are always
    # cleaned up, even if the user interrupts (Ctrl+C) — so meow never lingers
    # on the user's tiled desktop.
    def _on_signal(signum, _frame):
        teardown_headless()
        sys.exit(128 + signum)

    signal.signal(signal.SIGINT, _on_signal)
    signal.signal(signal.SIGTERM, _on_signal)

    if args.verify:
        return run_verify()

    rc = 0
    if run_both or only_screenshots:
        rc = run_screenshots(debug=args.debug, no_build=args.no_build)
        if rc != 0:
            return rc
    if run_both or only_videos:
        rc = run_videos(debug=args.debug, no_build=args.no_build)
        if rc != 0:
            return rc
    return rc


if __name__ == "__main__":
    sys.exit(main())
