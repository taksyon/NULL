#!/usr/bin/env python3
"""The music: four recordings, one for each level of danger, cut so that each can go round for ever.

    nix-shell -p 'python3.withPackages(p: [p.numpy])' --run 'python3 -B tools/pack_music.py [FOLDER]'

Needs FFmpeg on PATH. FOLDER holds the pieces as their author exported them: calm.mp3, noticed.mp3,
searching.mp3 and combat.mp3 (default assets/source/music, which is not in git). Writes
assets/sfx/music.bin, which the program embeds and src/audio/score.rs plays and blends.

The pieces
----------
Each is 192 seconds long. What is in them was measured, bar by bar, before anything was cut:

    calm       95 beats a minute, around D. Bars 0-19: a drone of D and A alone. Bars 20-59: a deep
               bass joins and changes every four bars, G, D, G, D ... Then a long G and a fade.
    noticed    96 beats a minute, a low D that is struck every second bar. From 35 s with its bass,
               from 65 s with small ticking sounds over it; a gap at 125 s, a fade at 185 s.
    searching  96, a pulse of sixteenth notes on a low B flat, the same all the way through.
    combat     96, drums and a distorted bass near G. Its parts change at 40, 60, 100 and 140 s.

The three of danger share their tempo, and their bars begin on whole multiples of 2.5 s from the
start of the file. That is what lets the game play two of them at once while one takes over from
the other. The calm piece is a little slower, but it has no beat that anything could stumble over.

What the game keeps
-------------------
    calm       bars 0-19 once, as the way in, then bars 20-59 round and round. They end where the
               bass steps from D to G and begin where it first arrives on G: a step the piece
               itself makes four times on the way.
    noticed    65 s to 125 s, 24 bars: the stretch with everything in it, up to the gap.
    searching  50 s to 130 s, 32 bars. Of all ends tried this is the one where the wave just
               before the end is the wave just before the beginning (alike to 0.91 of 1).
    combat     40 s to 140 s, 40 bars, all three of its parts. The end meets the beginning in the
               same kind of part as the piece's own change at 40 s.

The join
--------
The end of what repeats is not simply cut. Its last moment fades into what the recording played
just before the beginning, which then runs on into the beginning as it always did.

In the calm piece two copies of the same held notes meet there, each at another point of its slow
wobble, and they can cancel each other while one fades into the other. So the tool tries several
lengths and keeps the one in which the drone sags least. Below 110 Hz nothing fades before
the join. Instead the 40 ms after it take their bass from what followed the end in the
recording: the old bass has to ring on under the new one, as it does everywhere else in the piece,
or there is a hole between them.

The three with a beat are cut 3 ms before a bar begins, in the breath before the drum, and fade
over 20 ms. The ticks of the noticed piece come 16 ms later after the bar line than the drums
of the other two (measured), so it is cut that much later and falls together with them.

Format (little endian)
----------------------
    b"NMU2", u32 pieces
    per piece: 12-byte zero-padded name, u32 frames a second, u32 first frame in the file,
               u32 frames played once, u32 frames that repeat
    then every frame as two signed 16-bit numbers, left and right

Half the usual rate is enough for three of them: they have nothing above 5 kHz that could be
heard. The cymbals of the combat piece need the whole rate. Every piece is stored as loud as it
can be without clipping; how loud each is played is decided in src/audio/score.rs.
"""
import struct
import subprocess
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[1] / "assets"
# Seconds of one bar at the two tempos.
SLOWER, BAR = 240 / 95, 240 / 96
# A bar of the three with a beat begins this long after the cut.
BREATH = 0.003
# Where bass and the rest part for the join of the calm piece, in Hz.
SPLIT = (90.0, 130.0)
# The loudest moment of every piece as it is stored, 1 is full scale.
PEAK = 0.9

# name, frames a second, then in seconds of the recording: where the part that repeats begins,
# how much before it is played once, how long it is, the lengths of fade to try for the join,
# and the length of fade for the bass alone (None: bass fades with the rest).
PIECES = [
    # The bass of the calm piece arrives 50.645 s after the start of the file (measured).
    ("calm", 22050, 50.645, 20 * SLOWER, 40 * SLOWER, [0.5 + 0.125 * k for k in range(21)], 0.003),
    ("noticed", 22050, 65 - BREATH + 0.016, 0, 24 * BAR, [0.02], None),
    ("searching", 22050, 50 - BREATH, 0, 32 * BAR, [0.02], None),
    ("combat", 44100, 40 - BREATH, 0, 40 * BAR, [0.02], None),
]


def decode(path, rate):
    """The whole piece as floats, left and right."""
    raw = subprocess.run(
        ["ffmpeg", "-v", "error", "-i", str(path), "-af", f"aresample={rate}", "-ac", "2",
         "-f", "f32le", "-"], check=True, capture_output=True).stdout
    return np.frombuffer(raw, np.float32).reshape(-1, 2).astype(np.float64)


def split(piece, rate):
    """Bass and the rest. Added together they are the piece again, to the last digit."""
    spectrum = np.fft.rfft(piece, axis=0)
    hz = np.fft.rfftfreq(len(piece), 1 / rate)
    keep = np.clip((SPLIT[1] - hz) / (SPLIT[1] - SPLIT[0]), 0, 1)
    low = np.fft.irfft(spectrum * (0.5 - 0.5 * np.cos(np.pi * keep))[:, None], len(piece), axis=0)
    return low, piece - low


def cut(name, rate, begin, once, round_, fades, bass, folder):
    """One piece: what is played once and what repeats, joined, as floats."""
    sound = decode(folder / f"{name}.mp3", rate)
    begin, once, length = round(begin * rate), round(once * rate), round(round_ * rate)
    first, end = begin - once, begin + length
    longest, room = round(max(fades) * rate), rate
    if first < 0 or begin - longest - room < 0 or end + room > len(sound):
        sys.exit(f"{name}: the recording is too short for these numbers")

    # The two stretches that meet: the one before the end, and the one before the beginning.
    # A second more on either side keeps the edges of the filter out of what is used.
    old, new = sound[end - longest - room:end + room], sound[begin - longest - room:begin + room]
    if bass is None:
        old_low, old_high, new_low, new_high = 0 * old, old, 0 * new, new
    else:
        (old_low, old_high), (new_low, new_high) = split(old, rate), split(new, rate)

    # How alike the two sides of the join are, over the last 20 ms: 1 is the same wave.
    a, b = (x[room + longest - rate // 50:room + longest] for x in (old, new))
    alike = (a * b).sum() / np.sqrt((a * a).sum() * (b * b).sum())

    def join(seconds):
        """The last stretch before the end, and by how many dB it sags or swells."""
        slow = round(seconds * rate)
        fast = slow if bass is None else round(bass * rate)
        part = slice(room + longest - slow, room + longest)
        turn = np.linspace(0, 1, slow)[:, None]
        quick = np.clip((np.arange(slow) - (slow - fast) + 1) / fast, 0, 1)[:, None]
        if bass is not None:
            # The bass does not fade at all before the join: it rings on across it, see below.
            quick = quick * 0
        # Two strangers keep their loudness when the power of both adds up to one. Two of
        # the same wave would swell by 3 dB that way: for them the shares add up to one.
        if alike > 0.7:
            def share(t):
                return 1 - t, t
        else:
            def share(t):
                return np.cos(t * np.pi / 2), np.sin(t * np.pi / 2)
        (out, in_), (out_low, in_low) = share(turn), share(quick)
        high = old_high[part] * out + new_high[part] * in_
        low = old_low[part] * out_low + new_low[part] * in_low
        piece = max(8, min(rate // 10, slow // 2))

        def power(x):
            return np.convolve((x ** 2).sum(axis=1), np.ones(piece) / piece, "valid") + 1e-12
        if alike > 0.7:
            meant = (np.sqrt(power(old_high[part] * out)) + np.sqrt(power(new_high[part] * in_))) ** 2
        else:
            meant = power(old_high[part] * out) + power(new_high[part] * in_)
        worst = np.abs(10 * np.log10(power(high) / meant)).max()
        return worst, seconds, high + low

    tries = [join(seconds) for seconds in fades]
    if len(tries) > 1:
        for worst, seconds, _ in tries:
            print(f"  fading over {seconds:.2f} s: the drone is off by up to {worst:.1f} dB")
    worst, seconds, joined = min(tries, key=lambda t: t[0])

    out = sound[first:end].copy()
    out[-len(joined):] = joined
    if bass is not None:
        # Everywhere else the old bass note rings on for a moment under the new one. So the
        # first 40 ms take their bass from what followed the end in the recording, where the
        # same step is made, and hand over to their own.
        ring = round(0.04 * rate)
        after_low, _ = split(sound[end - room:end + ring + room], rate)
        own_low, _ = split(sound[begin - room:begin + ring + room], rate)
        hand = np.linspace(0, 1, ring)[:, None]
        out[once:once + ring] += (after_low[room:room + ring] - own_low[room:room + ring]) * (1 - hand)
    if once:
        # The file begins in the recording's own slow rise from nothing. Make sure of the nothing.
        rise = rate // 50
        out[:rise] *= np.linspace(0, 1, rise)[:, None]
    out *= PEAK / np.abs(out).max()
    loud = 20 * np.log10(np.sqrt((out[once:] ** 2).mean()))
    print(f"{name}: {first / rate:.3f} s to {end / rate:.3f} s of the recording, {once / rate:.1f} s once and "
          f"{length / rate:.1f} s round, joined over {seconds * 1000:.0f} ms (off by {worst:.1f} dB, "
          f"sides alike {alike:+.2f}), what repeats is at {loud:.1f} dB")
    return (name, rate, once, length, np.round(out * 32767).astype("<i2"))


def main():
    folder = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "source" / "music"
    pieces = [cut(*piece, folder) for piece in PIECES]
    head, body, at = b"NMU2" + struct.pack("<I", len(pieces)), b"", 0
    for name, rate, once, length, frames in pieces:
        head += name.encode().ljust(12, b"\0") + struct.pack("<4I", rate, at, once, length)
        body += frames.tobytes()
        at += len(frames)
    target = ROOT / "sfx" / "music.bin"
    target.write_bytes(head + body)
    print(f"{target.name}: {target.stat().st_size / 1e6:.1f} MB")


if __name__ == "__main__":
    main()
