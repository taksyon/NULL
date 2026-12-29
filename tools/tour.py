"""Photograph the mission and build contact sheets.

Usage: python3 tools/tour.py OUTPUT_FOLDER [NAME ...]

Runs the release build off screen, converts every picture to JPEG and puts six
of them on each sheet. Needs ImageMagick (`magick`).
"""
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

root = Path(__file__).resolve().parent.parent
out = Path(sys.argv[1]).resolve()
out.mkdir(parents=True, exist_ok=True)
for old in list(out.glob("tour-*")) + list(out.glob("sheet-*")):
    old.unlink()
env = dict(os.environ, SDL_VIDEODRIVER="offscreen", SDL_AUDIODRIVER="dummy")
subprocess.run([str(root / "target/release/null"), "--tour", *sys.argv[2:]],
               cwd=out, env=env, check=True)
shots = sorted(out.glob("tour-*.rgba"), key=lambda p: p.stat().st_mtime_ns)


def convert(raw):
    """One raw frame to JPEG. OpenGL rows run from the bottom up."""
    jpg = raw.with_suffix(".jpg")
    subprocess.run(["magick", "-size", "1280x720", "-depth", "8", f"rgba:{raw}", "-flip",
                    "-alpha", "off", "-quality", "90", str(jpg)], check=True)
    raw.unlink()
    return str(jpg)


def sheet(job):
    """Six pictures with their names on one page."""
    index, group = job
    subprocess.run(["magick", "montage", "-label", "%t", *group, "-tile", "2x3",
                    "-geometry", "800x450+4+4", "-background", "#111", "-fill", "white",
                    str(out / f"sheet-{index}.jpg")], check=True)


# A handful of threads keeps the machine responsive.
with ThreadPoolExecutor(8) as pool:
    pictures = list(pool.map(convert, shots))
    list(pool.map(sheet, enumerate(pictures[i:i + 6] for i in range(0, len(pictures), 6))))
print(len(pictures), "pictures in", out)
