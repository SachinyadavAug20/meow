#!/usr/bin/env python3
"""Live-motion headless 1080p demo recorder for `meow`.

Records genuine real-time screen video directly from the isolated Hyprland
`meow-qa` headless output while `meow`'s QA-only choreographer
(`MEOW_QA_DEMO_SCENE`) drives real typing, blinking carets, Vim motions, fuzzy
filtering, smooth scrolling, live Dark<->Light theme switching, Split Editor,
LSP hover/diagnostics, and Luna AI token streaming.

Zero global input injection (`wtype`/`ydotool`), zero windows on `eDP-1`,
silent 1080p H.264 output, and an automated anti-slideshow motion proof gate
that fails non-zero if consecutive active frames lack real motion.
"""

from __future__ import annotations

import argparse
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

from PIL import Image, ImageChops, ImageDraw, ImageFont

REPO_ROOT = Path(__file__).resolve().parent.parent
QA_DIR = REPO_ROOT / "tmp_qa"
DEMO_DIR = QA_DIR / "demo"
DEFAULT_MP4 = DEMO_DIR / "meow_demo.mp4"
DEFAULT_GIF = DEMO_DIR / "meow_preview.gif"
RELEASE_BIN = REPO_ROOT / "target" / "release" / "meow"
DEBUG_BIN = REPO_ROOT / "target" / "debug" / "meow"

QA_APP_ID = "meow-qa"
QA_HEADLESS_NAME = "meow-qa"
QA_HEADLESS_WORKSPACE = "98"

TARGET_W = 1920
TARGET_H = 1080
FPS = 30
FADE_S = 0.2
END_CARD_DURATION_S = 3.5

BG_RGB = (17, 19, 26)
FG_PRIMARY = (241, 244, 248)
ACCENT_MINT = (166, 240, 198)

# (scene_id, cli_args, record_duration_seconds)
SCENES: list[tuple[str, list[str], float]] = [
    ("scene1_coding", ["."], 9.8),
    ("scene2_search_theme", ["."], 9.5),
    ("scene3_split_lsp", ["."], 9.5),
    ("scene4_luna", ["."], 14.5),
]

FEATURES_DIR = DEMO_DIR / "features"
FEATURE_SCENES: list[tuple[str, str, list[str], float]] = [
    ("01_vim_editing_and_motions", "feat_01_vim", ["."], 12.5),
    ("02_navigation_and_search", "feat_02_nav", ["."], 12.5),
    ("03_git_and_command_runner", "feat_03_git_runner", ["."], 12.0),
    ("04_lsp_and_diagnostics", "feat_04_lsp", ["."], 10.5),
    ("05_luna_ai_full_workflow", "feat_05_luna", ["."], 15.5),
    ("06_previews_splits_and_themes", "feat_06_previews_themes", ["."], 12.5),
]

MOTION_SAMPLE_INTERVAL_S = 0.25
MOTION_PIXEL_DELTA = 8
MOTION_MIN_CHANGED_PIXELS = 20
MOTION_MIN_RATIO = 0.40

_ACTIVE_PROCS: list[subprocess.Popen] = []
_ACTIVE_HEADLESS_OUTPUT: str | None = None


def log(msg: str) -> None:
    print(f"[live-demo] {msg}", flush=True)


def check_tools() -> dict[str, str | None]:
    tools = {
        "ffmpeg": shutil.which("ffmpeg"),
        "ffprobe": shutil.which("ffprobe"),
        "grim": shutil.which("grim"),
        "hyprctl": shutil.which("hyprctl"),
        "wf-recorder": shutil.which("wf-recorder"),
        "wl-screenrec": shutil.which("wl-screenrec"),
        "rsvg-convert": shutil.which("rsvg-convert"),
    }
    for req in ("ffmpeg", "ffprobe", "hyprctl"):
        if not tools[req]:
            raise RuntimeError(f"Required tool not found on PATH: {req}")
    if not (tools["wf-recorder"] or tools["wl-screenrec"] or tools["grim"]):
        raise RuntimeError("Need wf-recorder, wl-screenrec, or grim on PATH")
    log("tools: " + ", ".join(f"{k}={'yes' if v else 'no'}" for k, v in tools.items()))
    return tools


def select_backend(tools: dict[str, str | None]) -> str:
    if tools["wf-recorder"]:
        return "wf-recorder"
    if tools["wl-screenrec"]:
        return "wl-screenrec"
    return "grim-burst"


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


def _hypr_eval(lua_code: str) -> None:
    subprocess.run(["hyprctl", "eval", lua_code], capture_output=True, text=True, timeout=3)


def setup_headless_output() -> tuple[str, str]:
    global _ACTIVE_HEADLESS_OUTPUT
    if not os.environ.get("HYPRLAND_INSTANCE_SIGNATURE"):
        raise RuntimeError("HYPRLAND_INSTANCE_SIGNATURE not set")
    before = {m.get("name", "") for m in _hypr_monitors()}
    res = subprocess.run(
        ["hyprctl", "output", "create", "headless", QA_HEADLESS_NAME],
        capture_output=True,
        text=True,
        timeout=5,
    )
    if res.returncode != 0:
        raise RuntimeError(f"Failed to create headless output: {res.stderr.strip() or res.stdout.strip()}")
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
        raise RuntimeError("Headless output did not appear in hyprctl monitors -j")
    out_name = created["name"]
    ws_id = str(created.get("activeWorkspace", {}).get("id") or QA_HEADLESS_WORKSPACE)
    _ACTIVE_HEADLESS_OUTPUT = out_name
    if _hypr_uses_lua():
        _hypr_eval(f'hl.monitor({{ output = "{out_name}", mode = "1920x1080@60", position = "auto", scale = 1 }})')
        _hypr_eval(f'hl.workspace_rule({{ workspace = "{ws_id}", monitor = "{out_name}", default = true }})')
        _hypr_eval(
            'hl.window_rule({ name = "meow-qa-isolation", enabled = true, '
            f'match = {{ class = "^({QA_APP_ID})$" }}, workspace = "{ws_id} silent", no_initial_focus = true }})'
        )
    else:
        for cmd in (
            ["hyprctl", "keyword", "monitor", f"{out_name},1920x1080@60,auto,1"],
            ["hyprctl", "keyword", "workspace", f"{ws_id}, monitor:{out_name}, default:true"],
            ["hyprctl", "keyword", "windowrulev2", f"workspace {ws_id} silent, class:^({QA_APP_ID})$"],
            ["hyprctl", "keyword", "windowrulev2", f"noinitialfocus, class:^({QA_APP_ID})$"],
        ):
            subprocess.run(cmd, capture_output=True, timeout=3)
    log(f"headless output ready: {out_name} (workspace {ws_id}, 1920x1080@60)")
    return out_name, ws_id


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


def _wait_for_qa_window(timeout_s: float = 10.0) -> dict:
    deadline = time.monotonic() + timeout_s
    while time.monotonic() < deadline:
        for c in _hypr_clients():
            if c.get("class") == QA_APP_ID or c.get("initialClass") == QA_APP_ID:
                sz = c.get("size", [0, 0])
                if sz[0] >= 1200 and sz[1] >= 700:
                    return c
        time.sleep(0.05)
    raise RuntimeError("Timed out waiting for meow-qa window on headless output")


def _record_with_wf_recorder(out_name: str, duration_s: float, dest_mp4: Path) -> None:
    cmd = [
        "wf-recorder",
        "-o", out_name,
        "-r", str(FPS),
        "-c", "libx264",
        "-p", "crf=18",
        "-p", "preset=medium",
        "-p", "pix_fmt=yuv420p",
        "-y",
        "-f", str(dest_mp4),
    ]
    rec = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, start_new_session=True)
    _ACTIVE_PROCS.append(rec)
    time.sleep(duration_s)
    _terminate_proc(rec, signal.SIGINT)
    _ACTIVE_PROCS.remove(rec)


def _record_with_wl_screenrec(out_name: str, duration_s: float, dest_mp4: Path) -> None:
    cmd = ["wl-screenrec", "-o", out_name, "--max-fps", str(FPS), "-f", str(dest_mp4)]
    rec = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, start_new_session=True)
    _ACTIVE_PROCS.append(rec)
    time.sleep(duration_s)
    _terminate_proc(rec, signal.SIGINT)
    _ACTIVE_PROCS.remove(rec)


def _record_with_grim_burst(
    out_name: str,
    geometry: str | None,
    duration_s: float,
    dest_mp4: Path,
) -> float:
    """High-rate live `grim` window capture (no OS bar, no mouse cursor)."""
    with tempfile.TemporaryDirectory(prefix="meow-demo-frames-") as tmp:
        tmp_dir = Path(tmp)
        frames: list[tuple[Path, float]] = []
        t_start = time.monotonic()
        idx = 0
        # Capture strictly the meow window region (`-g`) WITHOUT `-c` so neither
        # the OS top bar nor any mouse cursor arrow appears in the video.
        base_cmd = (
            ["grim", "-g", geometry, "-t", "jpeg", "-q", "95"]
            if geometry
            else ["grim", "-o", out_name, "-t", "jpeg", "-q", "95"]
        )
        while (time.monotonic() - t_start) < duration_s:
            t0 = time.monotonic()
            frame_path = tmp_dir / f"f_{idx:05d}.jpg"
            res = subprocess.run(
                [*base_cmd, str(frame_path)],
                capture_output=True,
                timeout=3,
            )
            if res.returncode == 0 and frame_path.exists():
                frames.append((frame_path, t0 - t_start))
                idx += 1
            else:
                time.sleep(0.02)
        if len(frames) < 10:
            raise RuntimeError(f"Captured too few live frames ({len(frames)}) on {out_name}")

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
        return len(frames) / duration_s


def record_scene(
    bin_path: Path,
    out_name: str,
    backend: str,
    scene_id: str,
    cli_args: list[str],
    duration_s: float,
    dest_mp4: Path,
    sample_png: Path,
) -> float:
    log(f"recording {scene_id} ({duration_s:.1f}s) via {backend}...")
    env = os.environ.copy()
    env["MEOW_QA_APP_ID"] = QA_APP_ID
    env["MEOW_QA_DEMO_SCENE"] = scene_id
    proc = subprocess.Popen(
        [str(bin_path), *cli_args],
        cwd=REPO_ROOT,
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
        start_new_session=True,
    )
    _ACTIVE_PROCS.append(proc)
    capture_fps = float(FPS)
    try:
        client = _wait_for_qa_window()
        # Wait until the target file/layout is mounted & painted so cuts never
        # flash the Home screen between scenes.
        time.sleep(0.80 if scene_id.startswith("feat_") else (0.55 if scene_id != "scene1_coding" else 0.45))
        # Re-read settled window geometry strictly inside the meow frame
        # (excludes Hyprland's reserved OS top bar and border).
        fresh = _wait_for_qa_window()
        at = fresh.get("at", client.get("at", [0, 0]))
        sz = fresh.get("size", client.get("size", [TARGET_W, TARGET_H]))
        geometry = f"{int(at[0])},{int(at[1])} {int(sz[0])}x{int(sz[1])}"
        log(f"  capturing region {geometry} (bar-free, cursor-free)")
        if backend == "wf-recorder":
            _record_with_wf_recorder(out_name, duration_s, dest_mp4)
        elif backend == "wl-screenrec":
            _record_with_wl_screenrec(out_name, duration_s, dest_mp4)
        else:
            capture_fps = _record_with_grim_burst(out_name, geometry, duration_s, dest_mp4)
    finally:
        _terminate_proc(proc)
        if proc in _ACTIVE_PROCS:
            _ACTIVE_PROCS.remove(proc)

    # Save a scene-start frame (proving zero Home-screen flash) and a mid-scene frame.
    sample_t = duration_s * (0.72 if scene_id == "scene1_coding" else 0.55)
    subprocess.run(
        [
            "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
            "-ss", f"{sample_t:.2f}",
            "-i", str(dest_mp4),
            "-frames:v", "1",
            str(sample_png),
        ],
        check=True,
    )
    start_png = sample_png.with_name(sample_png.stem + "_start.png")
    subprocess.run(
        [
            "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
            "-ss", "0.05",
            "-i", str(dest_mp4),
            "-frames:v", "1",
            str(start_png),
        ],
        check=True,
    )
    log(f"  done {scene_id}: ~{capture_fps:.1f} real fps -> {dest_mp4.name}")
    return capture_fps


def _pick_font(size: int) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    for path in (
        "/usr/share/fonts/TTF/JetBrainsMonoNerdFont-Regular.ttf",
        "/usr/share/fonts/TTF/JetBrainsMono-Regular.ttf",
        "/usr/share/fonts/noto/NotoSansMono-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    ):
        if os.path.exists(path):
            try:
                return ImageFont.truetype(path, size)
            except OSError:
                continue
    return ImageFont.load_default()


def build_end_card_mp4(dest_mp4: Path, rsvg_bin: str | None) -> None:
    canvas = Image.new("RGB", (TARGET_W, TARGET_H), BG_RGB)
    logo_svg = REPO_ROOT / "docs" / "screenshots" / "meow-logo.svg"
    logo_y_bottom = TARGET_H // 2 - 40
    if rsvg_bin and logo_svg.exists():
        with tempfile.NamedTemporaryFile(suffix=".png", delete=False) as tmp:
            tmp_png = Path(tmp.name)
        try:
            subprocess.run([rsvg_bin, "-w", "420", "-o", str(tmp_png), str(logo_svg)], check=True, capture_output=True)
            with Image.open(tmp_png) as im:
                logo = im.convert("RGBA")
                lx = (TARGET_W - logo.width) // 2
                ly = TARGET_H // 2 - logo.height - 20
                canvas.paste(logo, (lx, ly), logo)
                logo_y_bottom = ly + logo.height
        finally:
            tmp_png.unlink(missing_ok=True)
    draw = ImageDraw.Draw(canvas)
    for text, size, color, dy in (
        ("Code with intention.", 28, FG_PRIMARY, 28),
        ("github.com/SachinyadavAug20/Meow", 24, ACCENT_MINT, 80),
    ):
        font = _pick_font(size)
        bb = draw.textbbox((0, 0), text, font=font)
        draw.text(((TARGET_W - (bb[2] - bb[0])) // 2, logo_y_bottom + dy), text, font=font, fill=color)
    with tempfile.NamedTemporaryFile(suffix=".png", delete=False) as tmp:
        card_png = Path(tmp.name)
    try:
        canvas.save(card_png, "PNG")
        subprocess.run(
            [
                "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                "-loop", "1", "-framerate", str(FPS), "-t", f"{END_CARD_DURATION_S:.3f}",
                "-i", str(card_png),
                "-vf", "setsar=1,format=yuv420p",
                "-c:v", "libx264", "-crf", "18", "-preset", "medium", "-pix_fmt", "yuv420p",
                str(dest_mp4),
            ],
            check=True,
        )
    finally:
        card_png.unlink(missing_ok=True)


def ffprobe_duration(path: Path) -> float:
    out = subprocess.run(
        ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", str(path)],
        capture_output=True,
        text=True,
        check=True,
    )
    return float(out.stdout.strip())


def assemble_mp4(clips: list[Path], output_mp4: Path) -> None:
    """Assemble clips with crisp dip-to-dark (#0d1117) transitions (zero text ghosting)."""
    durs = [ffprobe_duration(c) for c in clips]
    dip_s = 0.08
    cmd = ["ffmpeg", "-y", "-hide_banner", "-loglevel", "error"]
    for c in clips:
        cmd.extend(["-i", str(c)])
    filters = []
    for i, dur in enumerate(durs):
        fades = []
        if i > 0:
            fades.append(f"fade=t=in:st=0:d={dip_s:.3f}:color=0x0d1117")
        if i < len(clips) - 1:
            out_st = max(0.0, dur - dip_s)
            fades.append(f"fade=t=out:st={out_st:.3f}:d={dip_s:.3f}:color=0x0d1117")
        fade_chain = ("," + ",".join(fades)) if fades else ""
        filters.append(
            f"[{i}:v]fps={FPS},scale={TARGET_W}:{TARGET_H}:flags=lanczos,setsar=1,format=yuv420p{fade_chain}[v{i}]"
        )
    inputs = "".join(f"[v{i}]" for i in range(len(clips)))
    filters.append(f"{inputs}concat=n={len(clips)}:v=1:a=0[vout]")
    timeline = sum(durs)
    cmd.extend([
        "-filter_complex", ";".join(filters),
        "-map", "[vout]",
        "-r", str(FPS),
        "-c:v", "libx264", "-crf", "18", "-preset", "medium",
        "-pix_fmt", "yuv420p", "-color_range", "tv", "-movflags", "+faststart",
        str(output_mp4),
    ])
    log(f"assembling {output_mp4} (~{timeline:.1f}s)...")
    subprocess.run(cmd, check=True)


def encode_preview_gif(scene_clips: list[Path], output_gif: Path) -> None:
    """Build a <= 6 MB crisp 800px 12fps preview GIF from live typing/fuzzy/Luna highlights."""
    with tempfile.TemporaryDirectory(prefix="meow-gif-") as tmp:
        tmp_dir = Path(tmp)
        parts = []
        for idx, (clip, start, dur) in enumerate([
            (scene_clips[0], 3.2, 3.0),
            (scene_clips[1], 1.5, 3.0),
            (scene_clips[3], 5.0, 4.0),
        ]):
            p = tmp_dir / f"p{idx}.mp4"
            subprocess.run(
                [
                    "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                    "-ss", f"{start:.2f}", "-t", f"{dur:.2f}", "-i", str(clip),
                    "-vf", "fps=12,scale=800:-1:flags=lanczos",
                    "-an", str(p),
                ],
                check=True,
            )
            parts.append(p)
        list_file = tmp_dir / "list.txt"
        list_file.write_text("\n".join(f"file '{p}'" for p in parts) + "\n")
        palette = tmp_dir / "palette.png"
        subprocess.run(
            [
                "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                "-f", "concat", "-safe", "0", "-i", str(list_file),
                "-vf", "palettegen=stats_mode=diff:max_colors=128",
                str(palette),
            ],
            check=True,
        )
        subprocess.run(
            [
                "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                "-f", "concat", "-safe", "0", "-i", str(list_file),
                "-i", str(palette),
                "-lavfi", "paletteuse=dither=bayer:bayer_scale=3",
                str(output_gif),
            ],
            check=True,
        )


def verify_motion_gate(mp4_path: Path, trim_end_s: float = END_CARD_DURATION_S + 0.5) -> tuple[float, int, int]:
    """Sample frames every 0.25s during active scenes and verify real motion.

    Counts a frame pair as moving when at least ``MOTION_MIN_CHANGED_PIXELS``
    luma pixels (at 640x360) shift by ``>= MOTION_PIXEL_DELTA``, so single
    keystrokes, blinking carets, fuzzy row filtering, scrolling, and token
    streaming are detected accurately while static slideshows fail.
    """
    total_dur = ffprobe_duration(mp4_path)
    active_dur = max(1.0, total_dur - trim_end_s)
    with tempfile.TemporaryDirectory(prefix="meow-motion-") as tmp:
        tmp_dir = Path(tmp)
        subprocess.run(
            [
                "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                "-t", f"{active_dur:.2f}",
                "-i", str(mp4_path),
                "-vf", f"fps={1.0 / MOTION_SAMPLE_INTERVAL_S:.2f},scale=640:360",
                str(tmp_dir / "m_%04d.png"),
            ],
            check=True,
        )
        frames = sorted(tmp_dir.glob("m_*.png"))
        if len(frames) < 4:
            raise RuntimeError(f"Motion gate sampled too few frames: {len(frames)}")
        moving_pairs = 0
        total_pairs = len(frames) - 1
        prev_im = Image.open(frames[0]).convert("L")
        for fp in frames[1:]:
            cur_im = Image.open(fp).convert("L")
            diff = ImageChops.difference(prev_im, cur_im)
            hist = diff.histogram()
            changed_px = sum(c for k, c in enumerate(hist) if k >= MOTION_PIXEL_DELTA)
            if changed_px >= MOTION_MIN_CHANGED_PIXELS:
                moving_pairs += 1
            prev_im.close()
            prev_im = cur_im
        prev_im.close()
        ratio = moving_pairs / max(1, total_pairs)
        return ratio, moving_pairs, total_pairs


def extract_keyframes(mp4_path: Path, out_dir: Path) -> list[Path]:
    """Extract 6 evenly spaced keyframes (start, 20%, 40%, 60%, 80%, end)."""
    out_dir.mkdir(parents=True, exist_ok=True)
    dur = ffprobe_duration(mp4_path)
    fracs = [0.02, 0.20, 0.40, 0.60, 0.80, 0.96]
    paths: list[Path] = []
    for i, f in enumerate(fracs):
        t = max(0.05, min(dur - 0.1, dur * f))
        dest = out_dir / f"k{i}.png"
        subprocess.run(
            [
                "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                "-ss", f"{t:.2f}", "-i", str(mp4_path),
                "-frames:v", "1", str(dest),
            ],
            check=True,
        )
        paths.append(dest)
    return paths


def run_feature_suite(
    bin_path: Path,
    out_name: str,
    backend: str,
    only_scene: str | None,
) -> int:
    FEATURES_DIR.mkdir(parents=True, exist_ok=True)
    selected = [
        item for item in FEATURE_SCENES
        if only_scene is None or only_scene in (item[0], item[1])
    ]
    if not selected:
        raise RuntimeError(f"Unknown --scene filter: {only_scene}")

    summary: list[dict] = []
    failed = False
    for out_stem, scene_id, cli_args, dur_s in selected:
        dest_mp4 = FEATURES_DIR / f"{out_stem}.mp4"
        frames_dir = FEATURES_DIR / "frames" / out_stem
        with tempfile.TemporaryDirectory(prefix="meow-feat-tmp-") as tmp:
            tmp_mp4 = Path(tmp) / "raw.mp4"
            sample_png = Path(tmp) / "sample.png"
            cap_fps = record_scene(
                bin_path, out_name, backend, scene_id, cli_args, dur_s, tmp_mp4, sample_png
            )
            subprocess.run(
                [
                    "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                    "-i", str(tmp_mp4),
                    "-c:v", "libx264", "-crf", "18", "-preset", "medium",
                    "-pix_fmt", "yuv420p", "-color_range", "tv", "-movflags", "+faststart",
                    str(dest_mp4),
                ],
                check=True,
            )
        ratio, moving, total = verify_motion_gate(dest_mp4, trim_end_s=0.1)
        keyframes = extract_keyframes(dest_mp4, frames_dir)
        actual_dur = ffprobe_duration(dest_mp4)
        mb = dest_mp4.stat().st_size / (1024 * 1024)
        ok = ratio >= MOTION_MIN_RATIO
        if not ok:
            failed = True
        row = {
            "video": dest_mp4.name,
            "scene": scene_id,
            "duration_s": round(actual_dur, 2),
            "size_mb": round(mb, 2),
            "capture_fps": round(cap_fps, 1),
            "motion": f"{moving}/{total}",
            "motion_ratio": round(ratio, 3),
            "keyframes": len(keyframes),
            "pass": ok,
        }
        summary.append(row)
        log(f"FEATURE {dest_mp4.name}: {actual_dur:.2f}s | {mb:.2f} MB | {cap_fps:.1f} fps | motion={moving}/{total} ({ratio:.3f}) | {'PASS' if ok else 'FAIL'}")

    report_path = FEATURES_DIR / "report.json"
    report_path.write_text(json.dumps(summary, indent=2) + "\n")
    log(f"wrote {report_path}")
    return 1 if failed else 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Record live-motion meow demo video.")
    parser.add_argument("--debug", action="store_true", help="Use target/debug/meow instead of release.")
    parser.add_argument("--no-build", action="store_true", help="Skip building meow.")
    parser.add_argument("--feature-suite", action="store_true", help="Record the 6 dedicated feature videos.")
    parser.add_argument("--scene", type=str, default=None, help="Record only one feature scene (name or id).")
    parser.add_argument("--out", type=Path, default=DEFAULT_MP4)
    parser.add_argument("--gif", type=Path, default=DEFAULT_GIF)
    args = parser.parse_args()

    atexit.register(teardown_headless)
    tools = check_tools()
    backend = select_backend(tools)
    bin_path = DEBUG_BIN if args.debug else RELEASE_BIN

    if not args.no_build:
        cmd = ["cargo", "build", "-p", "meow-code"] + ([] if args.debug else ["--release"])
        log(f"building {bin_path} ...")
        subprocess.run(cmd, cwd=REPO_ROOT, check=True)
    if not bin_path.exists():
        raise RuntimeError(f"Binary not found: {bin_path}")

    DEMO_DIR.mkdir(parents=True, exist_ok=True)
    out_name, _ws_id = setup_headless_output()
    if args.feature_suite or args.scene:
        rc = run_feature_suite(bin_path, out_name, backend, args.scene)
        teardown_headless()
        return rc
    scene_clips: list[Path] = []
    scene_fps: dict[str, float] = {}
    with tempfile.TemporaryDirectory(prefix="meow-demo-scenes-") as tmp:
        tmp_dir = Path(tmp)
        for idx, (scene_id, cli_args, dur_s) in enumerate(SCENES, start=1):
            clip = tmp_dir / f"{scene_id}.mp4"
            sample_png = DEMO_DIR / f"sample_s{idx}.png"
            scene_fps[scene_id] = record_scene(
                bin_path, out_name, backend, scene_id, cli_args, dur_s, clip, sample_png
            )
            scene_clips.append(clip)
        end_clip = tmp_dir / "end_card.mp4"
        build_end_card_mp4(end_clip, tools["rsvg-convert"])
        assemble_mp4([*scene_clips, end_clip], args.out)
        encode_preview_gif(scene_clips, args.gif)

    teardown_headless()

    ratio, moving, total = verify_motion_gate(args.out)
    probe = subprocess.run(
        [
            "ffprobe", "-v", "error",
            "-select_streams", "v:0",
            "-show_entries", "stream=codec_name,width,height,r_frame_rate,pix_fmt",
            "-show_entries", "format=duration,size",
            "-of", "json",
            str(args.out),
        ],
        capture_output=True,
        text=True,
        check=True,
    )
    info = json.loads(probe.stdout)
    mp4_mb = args.out.stat().st_size / (1024 * 1024)
    gif_mb = args.gif.stat().st_size / (1024 * 1024)
    log(f"backend={backend}")
    log(f"mp4={args.out} ({mp4_mb:.2f} MB) | gif={args.gif} ({gif_mb:.2f} MB)")
    log(f"ffprobe={json.dumps(info)}")
    log(f"per-scene capture fps: {scene_fps}")
    log(f"motion gate: {moving}/{total} pairs moving -> ratio={ratio:.3f} (min={MOTION_MIN_RATIO:.2f})")
    if ratio < MOTION_MIN_RATIO:
        log("ERROR: anti-slideshow motion gate FAILED!")
        return 1
    if gif_mb > 6.0:
        log(f"ERROR: preview GIF exceeds 6.0 MB ({gif_mb:.2f} MB)")
        return 1
    log("PASS: live-motion demo verified!")
    return 0


if __name__ == "__main__":
    sys.exit(main())
