#!/usr/bin/env python3
"""Headless 1080p launch demo video generator for meow.

Produces a silent, dark minimalist (Linear/Zed aesthetic) ~60s 1080p H.264 video
at ``tmp_qa/demo/meow_demo.mp4`` plus a lightweight ``< 3 MB`` preview GIF at
``tmp_qa/demo/meow_preview.gif`` — using ONLY isolated headless Hyprland
captures (``scripts/visual_qa.py --no-build``), crisp ``lanczos`` scaling, and
subtle 0.25s crossfades (zero TTS/voiceover, zero bouncing captions, zero
emojis, zero glitch/3D transitions).
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

REPO_ROOT = Path(__file__).resolve().parent.parent
QA_DIR = REPO_ROOT / "tmp_qa"
DEMO_DIR = QA_DIR / "demo"
DEFAULT_MP4 = DEMO_DIR / "meow_demo.mp4"
DEFAULT_GIF = DEMO_DIR / "meow_preview.gif"

CROSSFADE_S = 0.25
FPS = 30
TARGET_W = 1920
TARGET_H = 1080
BG_HEX = "#11131A"
BG_RGB = (17, 19, 26)
FG_MUTED = (148, 163, 184)
FG_PRIMARY = (241, 244, 248)
ACCENT_MINT = (166, 240, 198)

# Story-ordered scenarios with individual slide durations (seconds).
# 20 clips summing to 64.9s minus 19 * 0.25s (4.75s) crossfades = 60.15s.
DEMO_SLIDES: list[tuple[str, float]] = [
    ("01_home", 3.2),
    ("02_home_explorer", 3.2),
    ("03_editor_rust", 3.5),
    ("30_split_editor", 3.5),
    ("09_light_theme", 3.3),
    ("05_fuzzy_finder", 2.8),
    ("06_live_grep", 2.8),
    ("10_command_palette", 2.8),
    ("29_find_replace", 2.8),
    ("15_lsp_diagnostics", 2.8),
    ("17_lsp_hover", 2.8),
    ("18_lsp_rename", 2.8),
    ("31_problems_drawer", 2.8),
    ("37_luna_chat_trace", 4.3),
    ("38_luna_mention", 3.9),
    ("28_luna_diff", 4.3),
    ("39_luna_skills", 3.9),
    ("11_markdown_preview", 2.9),
    ("33_git_panel", 2.9),
]
END_CARD_DURATION_S = 3.5


def log(msg: str) -> None:
    print(f"[demo-rec] {msg}", flush=True)


def check_tools() -> dict[str, str | None]:
    tools = {
        "ffmpeg": shutil.which("ffmpeg"),
        "ffprobe": shutil.which("ffprobe"),
        "grim": shutil.which("grim"),
        "hyprctl": shutil.which("hyprctl"),
        "wf-recorder": shutil.which("wf-recorder"),
        "rsvg-convert": shutil.which("rsvg-convert"),
    }
    for name in ("ffmpeg", "ffprobe"):
        if not tools[name]:
            raise RuntimeError(f"Required tool not found on PATH: {name}")
    summary = ", ".join(
        f"{k}={'yes' if v else 'no'}" for k, v in tools.items()
    )
    log(f"tools: {summary}")
    return tools


def ensure_headless_captures(recapture: bool) -> None:
    """Ensure every story scenario PNG exists in tmp_qa/ via headless capture."""
    needed = [
        name
        for name, _dur in DEMO_SLIDES
        if recapture or not (QA_DIR / f"{name}.png").exists()
    ]
    if not needed:
        log(f"reusing {len(DEMO_SLIDES)} existing headless PNGs in {QA_DIR}")
        return

    # Capture in small batches of 3 so 7 GB RAM and Hyprland headless outputs stay clean.
    for i in range(0, len(needed), 3):
        batch = needed[i : i + 3]
        only_arg = ",".join(batch)
        log(f"capturing headless batch: {only_arg}")
        cmd = [
            sys.executable,
            str(REPO_ROOT / "scripts" / "visual_qa.py"),
            "--no-build",
            "--only",
            only_arg,
        ]
        res = subprocess.run(cmd, cwd=REPO_ROOT)
        if res.returncode != 0:
            raise RuntimeError(f"visual_qa.py failed on batch {only_arg}")


def _pick_font(size: int) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    candidates = [
        "/usr/share/fonts/TTF/JetBrainsMonoNerdFont-Regular.ttf",
        "/usr/share/fonts/TTF/JetBrainsMono-Regular.ttf",
        "/usr/share/fonts/noto/NotoSansMono-Regular.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
        "/usr/share/fonts/dejavu/DejaVuSansMono.ttf",
    ]
    for path in candidates:
        if os.path.exists(path):
            try:
                return ImageFont.truetype(path, size)
            except OSError:
                continue
    return ImageFont.load_default()


def build_end_card(dest: Path, rsvg_bin: str | None) -> None:
    """Render a crisp dark minimalist 1920x1080 end card with the meow logo."""
    canvas = Image.new("RGB", (TARGET_W, TARGET_H), BG_RGB)
    logo_svg = REPO_ROOT / "docs" / "screenshots" / "meow-logo.svg"
    logo_y_bottom = TARGET_H // 2 - 40

    if rsvg_bin and logo_svg.exists():
        with tempfile.NamedTemporaryFile(suffix=".png", delete=False) as tmp:
            tmp_png = Path(tmp.name)
        try:
            subprocess.run(
                [rsvg_bin, "-w", "420", "-o", str(tmp_png), str(logo_svg)],
                check=True,
                capture_output=True,
            )
            with Image.open(tmp_png) as logo_im:
                logo_rgba = logo_im.convert("RGBA")
                lx = (TARGET_W - logo_rgba.width) // 2
                ly = TARGET_H // 2 - logo_rgba.height - 20
                canvas.paste(logo_rgba, (lx, ly), logo_rgba)
                logo_y_bottom = ly + logo_rgba.height
        finally:
            tmp_png.unlink(missing_ok=True)

    draw = ImageDraw.Draw(canvas)
    tag_font = _pick_font(28)
    url_font = _pick_font(24)

    tagline = "Code with intention."
    tb = draw.textbbox((0, 0), tagline, font=tag_font)
    tw = tb[2] - tb[0]
    draw.text(
        ((TARGET_W - tw) // 2, logo_y_bottom + 28),
        tagline,
        font=tag_font,
        fill=FG_PRIMARY,
    )

    url = "github.com/SachinyadavAug20/Meow"
    ub = draw.textbbox((0, 0), url, font=url_font)
    uw = ub[2] - ub[0]
    draw.text(
        ((TARGET_W - uw) // 2, logo_y_bottom + 80),
        url,
        font=url_font,
        fill=ACCENT_MINT,
    )

    canvas.save(dest, "PNG")


def normalize_slide(src: Path, dst: Path) -> None:
    """Scale or center-pad a captured PNG to exact 1920x1080 using Lanczos."""
    with Image.open(src) as im:
        rgb = im.convert("RGB")
        if rgb.size == (TARGET_W, TARGET_H):
            rgb.save(dst, "PNG")
            return
        scale = min(TARGET_W / rgb.width, TARGET_H / rgb.height)
        nw = max(1, int(round(rgb.width * scale)))
        nh = max(1, int(round(rgb.height * scale)))
        resized = rgb.resize((nw, nh), Image.Resampling.LANCZOS)
        canvas = Image.new("RGB", (TARGET_W, TARGET_H), BG_RGB)
        canvas.paste(resized, ((TARGET_W - nw) // 2, (TARGET_H - nh) // 2))
        canvas.save(dst, "PNG")


def encode_demo_mp4(slides: list[tuple[Path, float]], output_mp4: Path) -> None:
    """Assemble slides with subtle 0.25s fade crossfades into 1080p H.264."""
    output_mp4.parent.mkdir(parents=True, exist_ok=True)
    cmd: list[str] = ["ffmpeg", "-y", "-hide_banner", "-loglevel", "error"]
    for path, dur in slides:
        cmd.extend(["-loop", "1", "-framerate", str(FPS), "-t", f"{dur:.3f}", "-i", str(path)])

    filter_parts: list[str] = []
    for idx in range(len(slides)):
        filter_parts.append(f"[{idx}:v]setsar=1,format=yuv420p[v{idx}]")

    prev_label = "v0"
    timeline_dur = slides[0][1]
    for idx in range(1, len(slides)):
        offset = timeline_dur - CROSSFADE_S
        out_label = f"xf{idx}" if idx < len(slides) - 1 else "vout"
        filter_parts.append(
            f"[{prev_label}][v{idx}]xfade=transition=fade:duration={CROSSFADE_S:.3f}:offset={offset:.3f}[{out_label}]"
        )
        prev_label = out_label
        timeline_dur += slides[idx][1] - CROSSFADE_S

    cmd.extend(
        [
            "-filter_complex",
            ";".join(filter_parts),
            "-map",
            f"[{prev_label}]",
            "-r",
            str(FPS),
            "-c:v",
            "libx264",
            "-crf",
            "18",
            "-preset",
            "medium",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
            str(output_mp4),
        ]
    )
    log(f"encoding {output_mp4} ({len(slides)} slides, ~{timeline_dur:.1f}s)...")
    subprocess.run(cmd, check=True)


def encode_preview_gif(input_mp4: Path, output_gif: Path) -> None:
    """Create a lightweight < 3 MB preview GIF via 2-pass palettegen/paletteuse."""
    with tempfile.TemporaryDirectory() as tmpdir:
        palette = Path(tmpdir) / "palette.png"
        for width, fps in ((960, 10), (800, 8), (640, 8)):
            vf = f"fps={fps},scale={width}:-1:flags=lanczos"
            subprocess.run(
                [
                    "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                    "-i", str(input_mp4),
                    "-vf", f"{vf},palettegen=stats_mode=diff",
                    str(palette),
                ],
                check=True,
            )
            subprocess.run(
                [
                    "ffmpeg", "-y", "-hide_banner", "-loglevel", "error",
                    "-i", str(input_mp4),
                    "-i", str(palette),
                    "-lavfi", f"{vf}[x];[x][1:v]paletteuse=dither=bayer:bayer_scale=3",
                    str(output_gif),
                ],
                check=True,
            )
            size_mb = output_gif.stat().st_size / (1024 * 1024)
            log(f"generated GIF ({width}px @ {fps}fps): {size_mb:.2f} MB")
            if size_mb < 3.0:
                return


def ffprobe_summary(path: Path) -> dict:
    out = subprocess.run(
        [
            "ffprobe",
            "-v",
            "error",
            "-show_entries",
            "format=duration,size:stream=width,height,codec_name,pix_fmt,avg_frame_rate",
            "-of",
            "json",
            str(path),
        ],
        check=True,
        capture_output=True,
        text=True,
    )
    return json.loads(out.stdout)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Record silent 1080p headless demo video for meow")
    parser.add_argument("--recapture", action="store_true", help="Force fresh headless capture of all demo scenes")
    parser.add_argument("--no-gif", action="store_true", help="Skip generating tmp_qa/demo/meow_preview.gif")
    parser.add_argument("--output", type=Path, default=DEFAULT_MP4, help="Output MP4 path")
    args = parser.parse_args(argv)

    tools = check_tools()
    ensure_headless_captures(args.recapture)

    DEMO_DIR.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory() as slide_dir_str:
        slide_dir = Path(slide_dir_str)
        slides: list[tuple[Path, float]] = []
        for idx, (name, dur) in enumerate(DEMO_SLIDES):
            src = QA_DIR / f"{name}.png"
            dst = slide_dir / f"{idx:02d}_{name}.png"
            normalize_slide(src, dst)
            slides.append((dst, dur))

        end_card = slide_dir / "99_end_card.png"
        build_end_card(end_card, tools.get("rsvg-convert"))
        slides.append((end_card, END_CARD_DURATION_S))
        encode_demo_mp4(slides, args.output)

    meta = ffprobe_summary(args.output)
    log(f"ffprobe: {json.dumps(meta)}")

    if not args.no_gif:
        encode_preview_gif(args.output, DEFAULT_GIF)

    return 0


if __name__ == "__main__":
    sys.exit(main())
