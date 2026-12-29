"""Fetch the pinned licensed source set. Normal builds never access the network.

The manifests under assets/ list every external file with its size and
checksum: catalog.json (Poly Haven models and materials), facades.json (tower
fronts from ambientCG), rig.json (the walking rig) and sounds.json (sound
effects). Files that already match are left alone.
With --check nothing is downloaded, and a missing or altered file is an error.

Sounds come in three shapes. Keys without a slash are single files from a pinned
Kenney mirror. Keys such as "sfx100/metal_01.ogg" are CC0 recordings published on
OpenGameArt, usually as one member of a larger archive. Keys that begin with
"freesound/" are CC0 recordings by Freesound users. Freesound itself only serves
people who are logged in, so these come one by one from a pinned copy of FSD50K,
a public collection of Freesound recordings published by the site's own team.
"""

import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
import zipfile

ROOT = Path(__file__).resolve().parents[1] / "assets"
# The same folder as the paths below resolve to, also when it is a link.
SOURCE = (ROOT / "source").resolve()

# Sites are told only that a script is asking, never who or for what project.
USER_AGENT = "Mozilla/5.0 (compatible; asset-fetch)"
# Recordings may only come from these places, whatever the manifest says. The long
# number pins one revision of the collection, so the files behind it can't change.
SOUND_HOSTS = (
    "https://opengameart.org/sites/default/files/",
    "https://huggingface.co/datasets/Fhrozen/FSD50k/resolve/ccf1acaff12f3f4a4c10052dddafbb6d22152c9b/clips/",
)


def source_path(path):
    """Where a source file really is. New recordings may wait in a second folder with
    the same layout as assets/source, named in NULL_NEW_SOURCES, until they are
    copied over."""
    waiting = os.environ.get("NULL_NEW_SOURCES")
    if waiting and not path.is_file() and path.is_relative_to(ROOT / "source"):
        return Path(waiting) / path.relative_to(ROOT / "source")
    return path


def verified(path, info):
    """True if the file on disk is exactly the one the manifest describes.

    Each publisher offers a different checksum: SHA-256 for OpenGameArt and
    Freesound files (measured by us), a Git blob ID for GitHub mirrors, MD5 for
    Poly Haven.
    """
    if "archive_sha256" in info or "license" in info:
        return path.is_file() and hashlib.sha256(path.read_bytes()).hexdigest() == info["sha256"]
    if "git_blob" in info:
        if not path.is_file() or path.stat().st_size != info["size"]:
            return False
        data = path.read_bytes()
        blob = f"blob {len(data)}\0".encode() + data
        if "sha256" in info and hashlib.sha256(data).hexdigest() != info["sha256"]:
            return False
        return (
            data.startswith(b"glTF" if path.name.startswith("CesiumMan.") else b"OggS")
            and hashlib.sha1(blob, usedforsecurity=False).hexdigest()
            == info["git_blob"]
        )
    return (
        path.is_file()
        and path.stat().st_size == info["size"]
        and hashlib.md5(path.read_bytes(), usedforsecurity=False).hexdigest()
        == info["md5"]
    )


def download(url, path):
    """Save a URL to a file, failing on any HTTP error."""
    subprocess.run(["curl", "-fsSL", "--retry", "3", "--max-time", "300",
                    "-A", USER_AGENT, "-o", str(path), url], check=True)


def fetch_sounds(check_only):
    """Restore the CC0 recordings, opening each archive only once."""
    entries = json.loads((ROOT / "sounds.json").read_text())
    missing = {}
    for name, info in entries.items():
        if "/" not in name:
            continue  # Handled with the Kenney files in fetch().
        path = Path(os.path.normpath(ROOT / "source" / "sounds" / name))
        if not path.is_relative_to(ROOT / "source" / "sounds") or not info["url"].startswith(SOUND_HOSTS):
            raise ValueError(name)
        if verified(source_path(path), info):
            continue
        if check_only:
            raise ValueError(f"Missing or modified source: {path}")
        missing.setdefault(info["url"], []).append((path, info))
    for url, wanted in missing.items():
        print("Downloading", url, flush=True)
        time.sleep(1)  # These are shared free services, so ask gently.
        # Unpack in a throwaway directory. Only members that match their
        # recorded checksum are ever copied into the project.
        with tempfile.TemporaryDirectory() as tmp:
            archive = Path(tmp) / "download"
            download(url, archive)
            for path, info in wanted:
                if "member" not in info:
                    data = archive.read_bytes()
                elif url.endswith(".zip"):
                    with zipfile.ZipFile(archive) as packed:
                        data = packed.read(info["member"])
                else:
                    tool = shutil.which("7z") or shutil.which("7zz")
                    if not tool:
                        raise SystemExit(f"7z is needed to unpack {url}")
                    data = subprocess.run([tool, "x", "-so", str(archive), info["member"]],
                                          check=True, stdout=subprocess.PIPE).stdout
                if hashlib.sha256(data).hexdigest() != info["sha256"]:
                    raise ValueError(f"Source checksum mismatch: {path.name}")
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(data)


def fetch_facades(check_only):
    """Tower fronts from ambientCG, one zip per front (facades.json)."""
    for name, entry in json.loads((ROOT / "facades.json").read_text()).items():
        folder = (ROOT / "source" / "facades" / name).resolve()
        if folder.parent != SOURCE / "facades" or not entry["url"].startswith("https://ambientcg.com/get?file="):
            raise ValueError(name)
        intact = lambda file, info: (folder / file).is_file() and hashlib.sha256(
            (folder / file).read_bytes()).hexdigest() == info["sha256"]
        missing = {f: i for f, i in entry["files"].items() if not intact(f, i)}
        if not missing:
            continue
        if check_only:
            raise ValueError(f"Missing or modified source: {folder}")
        print("Downloading", entry["url"], flush=True)
        with tempfile.TemporaryDirectory() as tmp:
            archive = Path(tmp) / "download"
            download(entry["url"], archive)
            with zipfile.ZipFile(archive) as packed:
                for file, info in missing.items():
                    data = packed.read(file)
                    if Path(file).name != file or hashlib.sha256(data).hexdigest() != info["sha256"]:
                        raise ValueError(f"Source checksum mismatch: {file}")
                    folder.mkdir(parents=True, exist_ok=True)
                    (folder / file).write_bytes(data)


def fetch(check_only=False):
    """Check, and unless check_only is set restore, every pinned source file."""
    fetch_sounds(check_only)
    fetch_facades(check_only)
    fetch_catalog(check_only)


def fetch_catalog(check_only=False):
    """The sources whose manifests list single files."""
    catalog = json.loads((ROOT / "catalog.json").read_text())
    sounds = json.loads((ROOT / "sounds.json").read_text())
    # Small furniture and litter, also from Poly Haven, kept in its own folder.
    clutter = json.loads((ROOT / "clutter.json").read_text())
    catalog.update({f"clutter/{k}": v for k, v in clutter.items()})
    catalog["kenney"] = {"files": {k: v for k, v in sounds.items() if "/" not in k}}
    catalog["cesium"] = {"files": json.loads((ROOT / "rig.json").read_text())}
    for asset, entry in catalog.items():
        prefix = (
            "https://raw.githubusercontent.com/KhronosGroup/glTF-Sample-Assets/"
            if asset == "cesium"
            else (
                "https://raw.githubusercontent.com/iwenzhou/kenney/"
                if asset == "kenney"
                else "https://dl.polyhaven.org/file/ph-assets/"
            )
        )
        for name, info in entry["files"].items():
            path = (ROOT / "source" / asset / name).resolve()
            if not path.is_relative_to(SOURCE) or not info["url"].startswith(
                prefix
            ):
                raise ValueError(name)
            if verified(path, info):
                continue
            if check_only:
                raise ValueError(f"Missing or modified source: {path}")
            print("Downloading", name, flush=True)
            path.parent.mkdir(parents=True, exist_ok=True)
            # Download beside the target and rename once verified, so an
            # interrupted run never leaves a half-written source file.
            tmp = path.with_suffix(path.suffix + ".part")
            download(info["url"], tmp)
            if not verified(tmp, info):
                raise ValueError(f"Source checksum mismatch: {name}")
            tmp.replace(path)


if __name__ == "__main__":
    fetch("--check" in sys.argv)
