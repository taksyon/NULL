"""Build, test, and benchmark both Legion GPUs. Keep software checks separate."""
import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

os.chdir(Path(__file__).resolve().parent)
for action in ("test", "build"):
    subprocess.run(["cargo", action, "--release", "--offline"], check=True)
binary = Path("target/release/null")
build = hashlib.sha256(binary.read_bytes()).hexdigest()[:12]
# Asset edits can change the scene without changing the executable.
asset_dir = Path(os.environ.get("NULL_ASSETS", "assets/packed")).resolve()
digest = hashlib.sha256()
for path in sorted(p for p in asset_dir.iterdir() if p.suffix in (".nmt", ".nms", ".nsk", ".nac", ".nfc", ".ncl")):
    digest.update(path.name.encode())
    with path.open("rb") as data:
        digest.update(hashlib.file_digest(data, "sha256").digest())
assets = digest.hexdigest()[:12]
history = Path("performance.jsonl")
past = [json.loads(line) for line in history.read_text().splitlines()] if history.exists() else []
devices = [
    ("RTX 5070", dict(__NV_PRIME_RENDER_OFFLOAD="1", __GLX_VENDOR_LIBRARY_NAME="nvidia")),
    ("890M", dict(DRI_PRIME="1002:150e")),
]
if "--software" in sys.argv:
    devices = [("llvmpipe", dict(LIBGL_ALWAYS_SOFTWARE="1"))]
legacy = "--legacy-geometry" in sys.argv
profile = "--profile-passes" in sys.argv
reference = None
failed = False
for device, settings in devices:
    env = os.environ.copy()
    for key in ("DRI_PRIME", "__NV_PRIME_RENDER_OFFLOAD", "__GLX_VENDOR_LIBRARY_NAME", "LIBGL_ALWAYS_SOFTWARE"):
        env.pop(key, None)
    env.update(settings, NULL_RENDERER=device, NULL_ASSETS=str(asset_dir))
    env["NULL_BENCH_FRAME"] = str(Path("target") / f"{device}.rgba")
    cmd = [str(binary), "--benchmark"]
    if profile:
        cmd.append("--profile-passes")
    if legacy:
        cmd.append("--legacy-geometry")
    present = "--no-swap" not in sys.argv
    if not present:
        cmd.append("--no-swap")
    if device == "llvmpipe":
        cmd.append("--quick")
    backends = ["offscreen"]
    if device != "llvmpipe" and env.get("DISPLAY"):
        backends.insert(0, "x11")
    if device != "llvmpipe":
        if "--wayland" in sys.argv:
            backends = ["wayland"]
        elif "--x11" in sys.argv:
            backends = ["x11"]
        elif env.get("WAYLAND_DISPLAY"):
            backends.insert(0, "wayland")
    for backend in backends:
        env["SDL_VIDEODRIVER"] = backend
        try:
            run = subprocess.run(cmd, env=env, capture_output=True, text=True, timeout=120)
        except subprocess.TimeoutExpired:
            run = subprocess.CompletedProcess(cmd, 124, "", "Benchmark timed out after 120 seconds")
        if not run.returncode:
            break
        if backend != backends[-1]:
            print(device, backend, "failed, trying next backend", run.stderr.strip())
    print("SDL", backend)
    print(run.stdout, end="")
    rows = re.findall(r"^(FULL|LOW|NO_AO|NO_SHADOWS)  2560x1600  (\d+) frames  ([\d.]+) FPS  median ([\d.]+) ms  p95 ([\d.]+) ms$", run.stdout, re.M)
    record = dict(time=datetime.datetime.now(datetime.timezone.utc).isoformat(), build=build, assets=assets,
                  geometry="lists" if legacy else "buffers", device=device, present=present, backend=backend, resolution="2560x1600", driver=run.stdout.splitlines()[:1])
    depth = re.search(r"^Depth (\d+) bits", run.stdout, re.M)
    if depth:
        record["depth_bits"] = int(depth[1])
    if run.returncode or [row[0] for row in rows] != (["FULL", "NO_AO", "NO_SHADOWS", "LOW"] if profile else ["FULL", "LOW"]):
        failed = True
        record["error"] = run.stderr.strip() or "Incomplete measurement"
        print(device, record["error"])
    else:
        # Sample every 37th pixel across the warmup frame, ignoring alpha.
        frame = Path(env["NULL_BENCH_FRAME"]).read_bytes()
        if len(frame) != 2560 * 1600 * 4:
            raise ValueError("Unexpected benchmark readback size")
        sample = b"".join(frame[c::148] for c in range(3))
        if reference is None:
            reference = sample
        else:
            error = sum(abs(a - b) for a, b in zip(reference, sample)) / len(sample)
            record["rgb_mae"] = round(error, 3)
            print(f"Mean RGB difference between GPUs {error:.3f} / 255")
            if error > 2.0:
                print("Inspect captures for rendering differences")
                record["visual_warning"] = True
                failed = True
        for mode, frames, fps, median, p95 in rows:
            stats = dict(frames=int(frames), fps=float(fps), median=float(median), p95=float(p95))
            split = re.search(rf"^{mode} mean draw ([\d.]+) ms swap ([\d.]+) ms$", run.stdout, re.M)
            if split:
                stats.update(draw_ms=float(split[1]), swap_ms=float(split[2]))
            record[mode] = stats
            previous = next((r[mode] for r in reversed(past) if r["device"] == device
                             and r.get("geometry", "lists") == record["geometry"]
                             and r.get("present", True) == present and r.get("backend", "offscreen") == backend
                             and r["resolution"] == record["resolution"] and mode in r
                             and r[mode]["frames"] == stats["frames"]), None)
            if previous and (stats["fps"] < previous["fps"] * .95 or stats["p95"] > previous["p95"] * 1.1):
                print(device, mode, "possible regression from", previous)
            if mode == "FULL" and device == "RTX 5070" and stats["fps"] < 60:
                print("Below RTX 60 FPS target")
    with history.open("a") as out:
        print(json.dumps(record), file=out)
sys.exit(int(failed))
