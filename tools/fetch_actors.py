"""Download and verify the Rocketbox sources that pack_actors.py needs.

    python3 -B tools/fetch_actors.py [--check] [directory]

Only needed to rebuild assets/packed/*.nac. The game itself never downloads
anything. The default directory is assets/source/rocketbox, which is also where
pack_actors.py looks. The set is about 0.95 GB, so it is not shipped with NULL.

assets/actors.json pins every file to one commit of Microsoft's repository with
its size and SHA-256. A file that does not match is never kept under its real
name, so a partial or altered download cannot reach the packer. --check verifies
an existing copy without touching the network.
"""

import hashlib
import json
from pathlib import Path
import subprocess
import sys

ASSETS = Path(__file__).resolve().parents[1] / "assets"
SOURCE = json.loads((ASSETS / "actors.json").read_text())["source"]


def intact(path, info):
    """Whether a file exists with the size and SHA-256 from the manifest."""
    if not path.is_file() or path.stat().st_size != info["size"]:
        return False
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest() == info["sha256"]


def fetch(root, check_only):
    """Verify every file under root, downloading what is missing or wrong."""
    base = SOURCE["url"]
    if not base.startswith("https://raw.githubusercontent.com/microsoft/Microsoft-Rocketbox/"):
        raise ValueError(f"unexpected download host: {base}")
    root = root.resolve()
    files = SOURCE["files"]
    for i, (name, info) in enumerate(files.items(), 1):
        path = (root / name).resolve()
        # A manifest entry must not be able to write outside the directory.
        if not path.is_relative_to(root):
            raise ValueError(f"path leaves the source directory: {name}")
        if intact(path, info):
            continue
        if check_only:
            raise SystemExit(f"Missing or modified: {path}")
        print(f"[{i}/{len(files)}] {name}", flush=True)
        path.parent.mkdir(parents=True, exist_ok=True)
        part = path.with_name(path.name + ".part")
        subprocess.run(
            ["curl", "--fail", "--silent", "--show-error", "--location",
             "--proto", "=https", "--proto-redir", "=https",
             "--max-filesize", str(info["size"]), "--retry", "3",
             "--user-agent", "asset-fetch/1.0", "--output", str(part), base + name],
            check=True)
        if not intact(part, info):
            part.unlink()
            raise SystemExit(f"Checksum mismatch: {name}")
        part.replace(path)
    print(f"{len(files)} files verified in {root}")


if __name__ == "__main__":
    args = sys.argv[1:]
    check = "--check" in args
    where = [a for a in args if a != "--check"]
    fetch(Path(where[0]) if where else ASSETS / "source/rocketbox", check)
