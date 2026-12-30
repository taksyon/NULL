#!/usr/bin/env python3
"""The grand piano on the fifth floor: 66 notes of a real one, made small enough for the program.

    nix-shell -p 'python3.withPackages(p: [p.numpy])' --run 'python3 -B tools/pack_piano.py [FOLDER]'

The recordings are a Steinway B from the Versilian Community Sample Library (CC0). assets/piano.json
names every file with its checksum. They are looked for in FOLDER (default assets/source/piano) and
fetched if they are missing. Every fourth semitone is there, soft, middle and strong, with the dampers of
all other strings down: src/audio/piano.rs adds what the pedal does. Writes assets/sfx/piano.bin.

Raw it would be 75 MB. A string is a handful of pure tones that change slowly, so each note is stored
as what it consists of: overlapping pieces of 46 ms are turned into 1024 strengths of frequency (an
MDCT). What remains after rounding is mostly noughts. The rounding is as rough as the ear allows, some 30 dB
below the tones around it. src/audio/grand.rs turns it back.

    b"NPF1", u32 notes
    per note: u8 key (60 is middle C), u8 touch (0 soft to 2 strong), i16 out of tune (1/100 of a
              cent), u32 length in samples, u32 first byte, u32 bytes
    then the streams, written by a binary arithmetic coder. Per piece of 46 ms, and in it first for the
    middle (left + right) and then for the side (left - right):
        how many bands are not empty, 5 bits
        per band: how much its step changed since the last piece, in 1.5 dB
        per frequency in these bands: a number, whose odds depend on its neighbours in this piece and the last
"""
import hashlib
import json
import struct
import sys
import urllib.parse
import urllib.request
from multiprocessing import Pool
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[1] / "assets"
HOP = 1024
WINDOW = np.sin(np.pi * (np.arange(2 * HOP) + 0.5) / (2 * HOP))
WAVES = np.sqrt(2 / HOP) * np.cos(np.pi / HOP * (np.arange(2 * HOP)[:, None] + 0.5 + HOP / 2) * (np.arange(HOP) + 0.5))
# The bands, in steps of 21.5 Hz. Above 15 kHz a piano has nothing to say.
EDGES = [0, 4, 8, 12, 16, 20, 24, 28, 32, 38, 44, 52, 62, 74, 88, 106, 128, 154, 186, 224, 270, 326, 394, 476, 575, 700]
BANDS = len(EDGES) - 1
CLOSE, FLOOR = 32.0, 5e-4  # dB between a tone and its noise, and the finest step
LEVELS = [1, 2, 3, 4, 5, 7, 9, 12, 16, 22, 30, 45]
LONG = 15  # numbers up to here are counted with odds of their own


def read(path):
    """A 24 bit stereo file."""
    data, at = path.read_bytes(), 12
    while at < len(data):
        kind, size = data[at:at + 4], struct.unpack("<I", data[at + 4:at + 8])[0]
        if kind == b"fmt " and struct.unpack("<HHI", data[at + 8:at + 16])[1:] != (2, 44100):
            raise ValueError(path)
        if kind == b"data":
            b = np.frombuffer(data[at + 8:at + 8 + size // 6 * 6], np.uint8).reshape(-1, 3).astype(np.int32)
            x = b[:, 0] | b[:, 1] << 8 | b[:, 2] << 16
            return (np.where(x >= 1 << 23, x - (1 << 24), x) / 2 ** 23).reshape(-1, 2)
        at += 8 + size + (size & 1)
    raise ValueError(path)


class Coder:
    """Writes yes or no, and needs the less space the more likely the answer was."""

    def __init__(self):
        self.low, self.wide, self.cache, self.wait, self.out = 0, 0xffffffff, 0, 1, bytearray()

    def shift(self):
        if self.low < 0xff000000 or self.low >= 1 << 32:
            carry = self.low >> 32
            while self.wait:
                self.out.append((self.cache + carry) & 255)
                self.cache = 255
                self.wait -= 1
            self.cache = self.low >> 24 & 255
        self.wait += 1
        self.low = (self.low & 0xffffff) << 8

    def bit(self, odds, i, yes):
        """`odds` holds two guesses that a bit is 0, one that learns fast and one that is steady."""
        a, b = odds[i]
        part = (self.wide >> 16) * (a + b >> 1)
        if yes:
            self.low += part
            self.wide -= part
            odds[i] = (a - (a >> 4), b - (b >> 7))
        else:
            self.wide = part
            odds[i] = (a + (65535 - a >> 4), b + (65535 - b >> 7))
        while self.wide < 1 << 24:
            self.wide = self.wide << 8 & 0xffffffff
            self.shift()

    def plain(self, yes):
        self.wide >>= 1
        if yes:
            self.low += self.wide
        while self.wide < 1 << 24:
            self.wide = self.wide << 8 & 0xffffffff
            self.shift()

    def count(self, odds, base, n):
        """A number: so many times yes, then no. Long ones end in plain digits."""
        for i in range(min(n, LONG)):
            self.bit(odds, base + i, 1)
        if n < LONG:
            self.bit(odds, base + n, 0)
            return
        rest = n - LONG + 1
        digits = rest.bit_length()
        for _ in range(digits - 1):
            self.plain(1)
        self.plain(0)
        for k in range(digits - 2, -1, -1):
            self.plain(rest >> k & 1)

    def end(self):
        for _ in range(5):
            self.shift()
        return bytes(self.out[1:])


def seconds(key):
    """How long a string is kept. High ones are silent long before that."""
    return float(np.interp(key, [22, 36, 48, 60, 72, 84, 96, 104], [12, 11, 10, 8.5, 6.5, 3.8, 1.9, 1.3]))


def out_of_tune(x, key):
    """In cents, from the lowest partial that is clearly there."""
    wanted = 440 * 2 ** ((key - 69) / 12)
    part = 1 if key > 40 else 2
    n = 1 << 18
    mono = x[2000:2000 + 44100].mean(1)
    power = np.abs(np.fft.rfft(mono * np.hanning(len(mono)), n))
    low, high = (int(wanted * part * 2 ** (c / 1200) * n / 44100) for c in (-60, 60))
    top = low + int(power[low:high].argmax())
    return 1200 * np.log2(top * 44100 / n / wanted / part)


def note(job):
    path, key, touch = job
    x = read(path)
    cents = out_of_tune(x, key)
    x = x[:int(seconds(key) * 44100)]
    # Nothing below 25 Hz but the steps of whoever recorded it.
    f = np.fft.rfft(x, 2 * len(x), axis=0)
    hz = np.fft.rfftfreq(2 * len(x), 1 / 44100)
    x = np.fft.irfft(f * (hz / 25)[:, None] ** 4 / (1 + (hz / 25)[:, None] ** 4), axis=0)[:len(x)]
    fade = int(len(x) * 0.45)
    x[-fade:] *= (np.cos(np.linspace(0, np.pi, fade)) * 0.5 + 0.5)[:, None]
    coder, tracks = Coder(), []
    for side in range(2):
        y = (x[:, 0] - x[:, 1] if side else x[:, 0] + x[:, 1]) / 2
        pieces = len(y) // HOP + 2
        y = np.concatenate([np.zeros(HOP), y, np.zeros(2 * HOP)])
        strengths = np.stack([(y[i * HOP:(i + 2) * HOP] * WINDOW) @ WAVES for i in range(pieces)])
        numbers, steps = np.zeros((pieces, EDGES[-1]), int), np.zeros((pieces, BANDS), int)
        for b in range(BANDS):
            part = strengths[:, EDGES[b]:EDGES[b + 1]]
            close = CLOSE - 6 * b / (BANDS - 1) - 3 * side
            step = np.sqrt(12 * (part ** 2).sum(1) * 10 ** (-close / 10) / part.shape[1])
            steps[:, b] = np.round(4 * np.log2(np.maximum(step, FLOOR * (1 + 2 * b / (BANDS - 1)))))
            v = part / 2.0 ** (steps[:, b:b + 1] / 4)
            numbers[:, EDGES[b]:EDGES[b + 1]] = np.sign(v) * np.floor(np.abs(v) + 0.42)
        tracks.append((numbers, steps))
    fresh = lambda n: [(32768, 32768)] * n
    filled, moved, sizes = [fresh(32) for _ in tracks], [fresh(3 * 17) for _ in tracks], [fresh((len(LEVELS) + 1) * (LONG + 1)) for _ in tracks]
    known = [[-40] * BANDS for _ in tracks]
    contexts = []
    for numbers, _ in tracks:
        a = np.minimum(np.abs(numbers), 40)
        p = np.zeros((a.shape[0] + 1, a.shape[1] + 3), int)
        p[1:, 2:-1] = a
        contexts.append(np.digitize(2 * p[1:, 1:-2] + p[1:, :-3] + 2 * p[:-1, 2:-1] + p[:-1, 1:-2] + p[:-1, 3:], LEVELS))
    for i in range(pieces):
        for t, (numbers, steps) in enumerate(tracks):
            row = numbers[i]
            some = np.nonzero(row)[0]
            bands = int(np.searchsorted(EDGES, some[-1], side="right")) if len(some) else 0
            at = 1
            for k in (4, 3, 2, 1, 0):
                yes = bands >> k & 1
                coder.bit(filled[t], at, yes)
                at = at * 2 + yes
            for b in range(bands):
                empty = not row[EDGES[b]:EDGES[b + 1]].any()
                by = 0 if empty else int(steps[i, b]) - known[t][b]
                known[t][b] += by
                coder.bit(moved[t], 0, by != 0)
                if by:
                    coder.bit(moved[t], 1, by < 0)
                    coder.count(moved[t], 2 + 17 * (by < 0), abs(by) - 1)
            context = contexts[t][i]
            for k in range(EDGES[bands]):
                v = int(row[k])
                coder.count(sizes[t], int(context[k]) * (LONG + 1), abs(v))
                if v:
                    coder.plain(v < 0)
    return key, touch, round(cents * 100), len(x), coder.end()


def fetch(folder):
    """What the list names, checked. Returns path, key and touch of every note."""
    jobs = []
    for name, info in json.loads((ROOT / "piano.json").read_text())["files"].items():
        path = folder / name
        if not path.exists():
            if not info["url"].startswith("https://raw.githubusercontent.com/sgossner/VCSL/"):
                raise ValueError(info["url"])
            folder.mkdir(parents=True, exist_ok=True)
            print("Downloading", name, flush=True)
            path.write_bytes(urllib.request.urlopen(urllib.request.Request(info["url"], headers={"User-Agent": "Mozilla/5.0 (compatible; asset-fetch)"}), timeout=120).read())
        data = path.read_bytes()
        if len(data) != info["size"] or hashlib.sha256(data).hexdigest() != info["sha256"]:
            raise ValueError(f"not the file that was listed: {path}")
        jobs.append((path, info["key"], info["touch"]))
    return sorted(jobs, key=lambda j: j[1:])


def main():
    with Pool() as pool:
        notes = pool.map(note, fetch(Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "source" / "piano"), 1)
    head, body = b"NPF1" + struct.pack("<I", len(notes)), b""
    first = 8 + 16 * len(notes)
    for key, touch, cents, long, stream in notes:
        head += struct.pack("<BBhIII", key, touch, cents, long, first + len(body), len(stream))
        body += stream
    (ROOT / "sfx" / "piano.bin").write_bytes(head + body)
    print("out of tune, in cents:", " ".join(f"{n[0]}:{n[2] / 100:+.0f}" for n in notes if n[1] == 1))
    print(len(notes), "notes,", round(sum(n[3] for n in notes) / 44100), "s,", len(head + body), "bytes")


if __name__ == "__main__":
    main()
