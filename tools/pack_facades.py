"""Pack the ambientCG tower fronts into block-compressed textures for the city.

Each front becomes packed/facade_<name>.nfc:

    b"NFC1", u32 size, u32 mip levels,
    DXT5 mip chain (display-encoded colour times cavities, roughness in alpha),
    DXT1 mip chain (light coming out of the windows, display-encoded)

Block compression keeps eight fronts of 2048 pixels at 67 MB of video memory
instead of 350. ImageMagick does the compression.
"""
import json
import struct
import subprocess
import sys
import tempfile
from pathlib import Path

from fetch_assets import ROOT, fetch_facades

SIZE = 2048
LEVELS = 12  # 2048, 1024 ... 1


def chain(size, block):
    """Bytes of a full mip chain."""
    return sum(max(1, (size >> i) // 4 + ((size >> i) % 4 > 0)) ** 2 * block for i in range(LEVELS))


def compress(args, kind, work):
    """Run ImageMagick and return the raw blocks without the DDS header."""
    path = Path(work) / f"{kind}.dds"
    subprocess.run(["magick", *map(str, args), "-define", f"dds:compression={kind}",
                    "-define", f"dds:mipmaps={LEVELS - 1}", str(path)], check=True)
    data = path.read_bytes()
    want = chain(SIZE, 16 if kind == "dxt5" else 8)
    if data[:4] != b"DDS " or len(data) != 128 + want:
        raise ValueError(f"unexpected DDS: {len(data)} instead of {128 + want}")
    return data[128:]


def pack(name, entry):
    folder = ROOT / "source" / "facades" / name
    file = {m: folder / f"Facade{name}_2K-JPG_{m}.jpg"
            for m in ("Color", "Emission", "Roughness", "AmbientOcclusion")}
    # The curtain wall comes without cavities: plain colour is fine there.
    shade = [file["AmbientOcclusion"], "-colorspace", "sRGB", "-compose", "multiply", "-composite"] \
        if file["AmbientOcclusion"].name in entry["files"] else []
    with tempfile.TemporaryDirectory() as work:
        colour = compress([file["Color"], *shade, "(", file["Roughness"], "-colorspace", "gray", ")",
                           "-alpha", "off", "-compose", "copy-opacity", "-composite"], "dxt5", work)
        light = compress([file["Emission"], "-alpha", "off"], "dxt1", work)
    data = b"NFC1" + struct.pack("<II", SIZE, LEVELS) + colour + light
    path = ROOT / "packed" / f"facade_{name}.nfc"
    path.unlink(missing_ok=True)  # It may be a link to a shared file.
    path.write_bytes(data)
    print(path.name, len(data), flush=True)


if __name__ == "__main__":
    fetch_facades(check_only=True)
    for key, value in json.loads((ROOT / "facades.json").read_text()).items():
        if len(sys.argv) < 2 or key in sys.argv[1:]:
            pack(key, value)
