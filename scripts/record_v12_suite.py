#!/usr/bin/env python3
"""V12.0 Full-Power Live-Motion Suite Recorder (Smart Indent, Multi-Lang LSP, Live NVIDIA NIM).

Reuses the isolated Hyprland `meow-qa` headless helpers from
`scripts/record_demo_headless.py`. Uses `NVIDIA_API_KEY` STRICTLY in memory as
an environment variable passed to the child `meow` process — NEVER writes,
prints, or logs the key anywhere.

Enforces the stricter V12.0 anti-PPT motion gate:
  - motion_ratio >= 0.60 (consecutive 0.25s intervals with real visual motion)
  - max_static_run <= 1.5s (excluding the 3s minimalist end card)
"""

from __future__ import annotations

import atexit
import json
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from PIL import Image, ImageChops

REPO_ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO_ROOT / "scripts"))
import record_demo_headless as base  # noqa: E402

FEATURES_DIR = base.DEMO_DIR / "features"
FRAMES_DIR = base.DEMO_DIR / "v12_frames"
FLAGSHIP_MP4 = base.DEMO_DIR / "meow_demo.mp4"
FLAGSHIP_GIF = base.DEMO_DIR / "meow_preview.gif"

V12_MOTION_MIN_RATIO = 0.60
V12_MAX_STATIC_S = 1.50
SAMPLE_INTERVAL_S = 0.25
PIXEL_DELTA = 8
MIN_CHANGED_PX = 20

# (output_stem, scene_id, record_duration_s, needs_nvidia_key)
V12_VIDEOS: list[tuple[str, str, float, bool]] = [
    ("01_smart_coding_and_multilang_lsp", "v12_01_coding_lsp", 15.0, False),
    ("02_luna_ai_live_nvidia", "v12_02_luna_nvidia", 32.0, True),
    ("03_power_workflow_git_grep_split_themes", "v12_03_power_workflow", 17.5, False),
]


def _frames_have_motion(im_a: Image.Image, im_b: Image.Image) -> bool:
    diff = ImageChops.difference(im_a, im_b)
    hist = diff.histogram()
    return sum(c for k, c in enumerate(hist) if k >= PIXEL_DELTA) >= MIN_CHANGED_PX


def verify_anti_ppt_gate(mp4_path: Path, trim_end_s: float = 0.1) -> dict:
    """Enforce motion_ratio >= 0.60 AND max_static_run <= 1.5s."""
    total_dur = base.ffprobe_duration(mp4_path)
    active_dur = max(1.0, total_dur - trim_end_s)
    with tempfile.TemporaryDirectory(prefix="meow-v12-gate-") as tmp:
        td = Path(tmp)
        subprocess.run(
            [
                "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                "-t", f"{active_dur:.2f}",
                "-i", str(mp4_path),
                "-vf", f"fps={1.0 / SAMPLE_INTERVAL_S:.2f},scale=640:360",
                str(td / "g_%04d.png"),
            ],
            check=True,
        )
        files = sorted(td.glob("g_*.png"))
        if len(files) < 4:
            raise RuntimeError(f"Too few frames sampled from {mp4_path.name}: {len(files)}")
        prev = Image.open(files[0]).convert("L")
        moving = 0
        cur_static = 0
        max_static = 0
        for fp in files[1:]:
            cur = Image.open(fp).convert("L")
            if _frames_have_motion(prev, cur):
                moving += 1
                cur_static = 0
            else:
                cur_static += 1
                if cur_static > max_static:
                    max_static = cur_static
            prev.close()
            prev = cur
        prev.close()
        total_pairs = len(files) - 1
        ratio = moving / max(1, total_pairs)
        max_static_s = max_static * SAMPLE_INTERVAL_S
        return {
            "duration_s": round(total_dur, 2),
            "moving_pairs": f"{moving}/{total_pairs}",
            "motion_ratio": round(ratio, 3),
            "max_static_run_s": round(max_static_s, 2),
            "pass": ratio >= V12_MOTION_MIN_RATIO and max_static_s <= V12_MAX_STATIC_S,
        }


def _record_live_scene_compact(
    bin_path: Path,
    out_name: str,
    scene_id: str,
    duration_s: float,
    dest_mp4: Path,
    pass_nvidia_key: bool,
    max_hold_s: float = 0.75,
) -> float:
    """Capture real live frames from `meow-qa` window, capping static pauses."""
    env = os.environ.copy()
    env["MEOW_QA_APP_ID"] = base.QA_APP_ID
    env["MEOW_QA_DEMO_SCENE"] = scene_id
    if pass_nvidia_key:
        key = os.environ.get("NVIDIA_API_KEY", "").strip()
        if not key or key == "PASTE_YOUR_NVIDIA_API_KEY_HERE":
            raise RuntimeError("NVIDIA_API_KEY missing or placeholder — aborting live AI recording")
        env["NVIDIA_API_KEY"] = key
    else:
        env.pop("NVIDIA_API_KEY", None)

    base.log(f"recording {scene_id} (up to {duration_s:.1f}s, nvidia_env={'set' if pass_nvidia_key else 'unset'})...")
    proc = subprocess.Popen(
        [str(bin_path), "."],
        cwd=REPO_ROOT,
        env=env,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
        start_new_session=True,
    )
    base._ACTIVE_PROCS.append(proc)
    try:
        client = base._wait_for_qa_window()
        time.sleep(0.85)
        fresh = base._wait_for_qa_window()
        at = fresh.get("at", client.get("at", [0, 0]))
        sz = fresh.get("size", client.get("size", [base.TARGET_W, base.TARGET_H]))
        geometry = f"{int(at[0])},{int(at[1])} {int(sz[0])}x{int(sz[1])}"
        base.log(f"  capturing {geometry} (bar-free, cursor-free)")

        with tempfile.TemporaryDirectory(prefix="meow-v12-frames-") as tmp:
            td = Path(tmp)
            raw_frames: list[tuple[Path, float]] = []
            t0 = time.monotonic()
            idx = 0
            while (time.monotonic() - t0) < duration_s:
                ts = time.monotonic() - t0
                fp = td / f"f_{idx:05d}.jpg"
                res = subprocess.run(
                    ["grim", "-g", geometry, "-t", "jpeg", "-q", "95", str(fp)],
                    capture_output=True,
                    timeout=3,
                )
                if res.returncode == 0 and fp.exists():
                    raw_frames.append((fp, ts))
                    idx += 1
                else:
                    time.sleep(0.02)
            if len(raw_frames) < 12:
                raise RuntimeError(f"Too few frames captured for {scene_id}: {len(raw_frames)}")

            # Compact static holds > max_hold_s (keeps 100% genuine frames, trims dead wait).
            kept: list[tuple[Path, float]] = [raw_frames[0]]
            prev_l = Image.open(raw_frames[0][0]).convert("L").resize((320, 180))
            run_static_s = 0.0
            for i in range(1, len(raw_frames)):
                fp, ts = raw_frames[i]
                dt = max(0.02, ts - raw_frames[i - 1][1])
                cur_l = Image.open(fp).convert("L").resize((320, 180))
                moving = _frames_have_motion(prev_l, cur_l)
                if moving:
                    kept.append((fp, min(dt, 0.25)))
                    run_static_s = 0.0
                else:
                    run_static_s += dt
                    if run_static_s <= max_hold_s:
                        kept.append((fp, min(dt, 0.25)))
                prev_l.close()
                prev_l = cur_l
            prev_l.close()

            concat_path = td / "frames.ffconcat"
            lines = ["ffconcat version 1.0"]
            for fp, dur in kept:
                lines.append(f"file '{fp}'")
                lines.append(f"duration {max(0.03, dur):.4f}")
            lines.append(f"file '{kept[-1][0]}'")
            concat_path.write_text("\n".join(lines) + "\n")

            subprocess.run(
                [
                    "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                    "-f", "concat", "-safe", "0", "-i", str(concat_path),
                    "-vf", f"scale={base.TARGET_W}:{base.TARGET_H}:flags=lanczos:in_range=full:out_range=tv,setsar=1,format=yuv420p",
                    "-r", str(base.FPS),
                    "-c:v", "libx264", "-crf", "18", "-preset", "medium",
                    "-pix_fmt", "yuv420p", "-color_range", "tv", "-movflags", "+faststart",
                    str(dest_mp4),
                ],
                check=True,
            )
            return len(raw_frames) / max(1.0, duration_s)
    finally:
        base._terminate_proc(proc)
        if proc in base._ACTIVE_PROCS:
            base._ACTIVE_PROCS.remove(proc)


def encode_flagship_gif(v12_mp4s: list[Path], out_gif: Path) -> None:
    with tempfile.TemporaryDirectory(prefix="meow-v12-gif-") as tmp:
        td = Path(tmp)
        parts: list[Path] = []
        for idx, (clip, start, dur) in enumerate([
            (v12_mp4s[0], 1.5, 3.2),
            (v12_mp4s[1], 3.0, 3.8),
            (v12_mp4s[2], 2.0, 3.0),
        ]):
            cd = base.ffprobe_duration(clip)
            st = min(start, max(0.0, cd - 1.5))
            d = min(dur, max(1.0, cd - st))
            p = td / f"g{idx}.mp4"
            subprocess.run(
                [
                    "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                    "-ss", f"{st:.2f}", "-t", f"{d:.2f}", "-i", str(clip),
                    "-vf", "fps=12,scale=800:-1:flags=lanczos", "-an", str(p),
                ],
                check=True,
            )
            parts.append(p)
        list_file = td / "list.txt"
        list_file.write_text("\n".join(f"file '{p}'" for p in parts) + "\n")
        palette = td / "palette.png"
        subprocess.run(
            [
                "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                "-f", "concat", "-safe", "0", "-i", str(list_file),
                "-vf", "palettegen=stats_mode=diff:max_colors=128", str(palette),
            ],
            check=True,
        )
        subprocess.run(
            [
                "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                "-f", "concat", "-safe", "0", "-i", str(list_file),
                "-i", str(palette),
                "-lavfi", "paletteuse=dither=bayer:bayer_scale=3", str(out_gif),
            ],
            check=True,
        )


def main() -> int:
    atexit.register(base.teardown_headless)
    tools = base.check_tools()
    bin_path = base.RELEASE_BIN
    if not bin_path.exists():
        raise RuntimeError(f"Release binary not found: {bin_path}")

    FEATURES_DIR.mkdir(parents=True, exist_ok=True)
    FRAMES_DIR.mkdir(parents=True, exist_ok=True)

    only_stems = set(sys.argv[1:]) if len(sys.argv) > 1 else None
    out_name, _ws_id = base.setup_headless_output()
    clips: list[Path] = []
    report: list[dict] = []
    all_ok = True
    try:
        for stem, scene_id, dur_s, needs_key in V12_VIDEOS:
            dest_mp4 = FEATURES_DIR / f"{stem}.mp4"
            if only_stems is not None and stem not in only_stems and dest_mp4.exists():
                gate = verify_anti_ppt_gate(dest_mp4, trim_end_s=0.1)
                size_mb = dest_mp4.stat().st_size / (1024 * 1024)
                row = {"video": dest_mp4.name, "reused": True, "size_mb": round(size_mb, 2), **gate}
                report.append(row)
                if not gate["pass"]:
                    all_ok = False
                base.log(f"REUSE {dest_mp4.name}: {gate['duration_s']}s | {size_mb:.2f} MB | motion={gate['moving_pairs']} ({gate['motion_ratio']}) | max_static={gate['max_static_run_s']}s | {'PASS' if gate['pass'] else 'FAIL'}")
                clips.append(dest_mp4)
                continue
            max_hold = 0.55 if needs_key else 0.70
            cap_fps = _record_live_scene_compact(
                bin_path, out_name, scene_id, dur_s, dest_mp4, needs_key, max_hold_s=max_hold
            )
            gate = verify_anti_ppt_gate(dest_mp4, trim_end_s=0.1)
            base.extract_keyframes(dest_mp4, FRAMES_DIR / stem)
            size_mb = dest_mp4.stat().st_size / (1024 * 1024)
            row = {"video": dest_mp4.name, "capture_fps": round(cap_fps, 1), "size_mb": round(size_mb, 2), **gate}
            report.append(row)
            if not gate["pass"]:
                all_ok = False
            base.log(f"V12 {dest_mp4.name}: {gate['duration_s']}s | {size_mb:.2f} MB | {cap_fps:.1f} fps | motion={gate['moving_pairs']} ({gate['motion_ratio']}) | max_static={gate['max_static_run_s']}s | {'PASS' if gate['pass'] else 'FAIL'}")
            clips.append(dest_mp4)

        with tempfile.TemporaryDirectory(prefix="meow-v12-end-") as tmp:
            end_mp4 = Path(tmp) / "end_card.mp4"
            base.build_end_card_mp4(end_mp4, tools["rsvg-convert"])
            base.assemble_mp4([*clips, end_mp4], FLAGSHIP_MP4)
        encode_flagship_gif(clips, FLAGSHIP_GIF)
    finally:
        base.teardown_headless()

    flag_gate = verify_anti_ppt_gate(FLAGSHIP_MP4, trim_end_s=base.END_CARD_DURATION_S + 0.4)
    base.extract_keyframes(FLAGSHIP_MP4, FRAMES_DIR / "meow_demo")
    flag_mb = FLAGSHIP_MP4.stat().st_size / (1024 * 1024)
    gif_mb = FLAGSHIP_GIF.stat().st_size / (1024 * 1024)
    flag_row = {"video": FLAGSHIP_MP4.name, "size_mb": round(flag_mb, 2), "gif_mb": round(gif_mb, 2), **flag_gate}
    report.append(flag_row)
    if not flag_gate["pass"] or gif_mb > 6.0:
        all_ok = False
    base.log(f"FLAGSHIP {FLAGSHIP_MP4.name}: {flag_gate['duration_s']}s | {flag_mb:.2f} MB | gif={gif_mb:.2f} MB | motion={flag_gate['moving_pairs']} ({flag_gate['motion_ratio']}) | max_static={flag_gate['max_static_run_s']}s | {'PASS' if flag_gate['pass'] else 'FAIL'}")

    (FEATURES_DIR / "v12_report.json").write_text(json.dumps(report, indent=2) + "\n")
    return 0 if all_ok else 1


if __name__ == "__main__":
    sys.exit(main())
