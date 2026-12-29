"""Compare deterministic GPU buffer and display-list renders without a display."""
import argparse
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def capture(directory, options):
    env = dict(os.environ, SDL_VIDEODRIVER="offscreen", LIBGL_ALWAYS_SOFTWARE="1",
               SDL_AUDIODRIVER="dummy")
    subprocess.run([ROOT / "target/release/null", "--capture", "--details", *options],
                   cwd=directory, check=True, env=env, timeout=150)


def compare(options):
    with tempfile.TemporaryDirectory() as current, tempfile.TemporaryDirectory() as old:
        capture(current, options)
        capture(old, [*options, "--legacy-geometry"])
        failed = []
        for frame in range(18):
            name = f"frame{frame}.rgba"
            a, b = [(Path(d) / name).read_bytes() for d in (current, old)]
            if len(a) != 1280 * 720 * 4 or len(a) != len(b):
                raise ValueError(f"{name}: unexpected readback size")
            # Skip alpha. Check both the whole frame and isolated strong errors.
            total = peak = changed = 0
            if a != b:
                for channel in range(3):
                    for x, y in zip(a[channel::4], b[channel::4]):
                        if x != y:
                            error = abs(x - y)
                            total += error
                            peak = max(peak, error)
                            changed += error > 16
            mean = total / (1280 * 720 * 3)
            print(f"{name}: mean {mean:.6f}, peak {peak}, channels over 16: {changed}")
            if mean > 0.02 or changed > 200:
                failed.append(frame)
        if failed:
            raise SystemExit(f"Inspect differing frames: {failed}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--procedural", action="store_true")
    parser.add_argument("--low", action="store_true")
    args = parser.parse_args()
    compare([f"--{flag}" for flag, enabled in vars(args).items() if enabled])
