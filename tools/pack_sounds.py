"""Bake every sound the game embeds into one file, assets/sfx/bank.bin.

Run with FFmpeg on PATH:

    python3 -B tools/fetch_assets.py --check
    python3 -B tools/pack_sounds.py

How a sound is made
-------------------
A finished game sound is rarely one recording. A guard's boot on a metal deck,
for example, is a boot recording plus a short ring from a struck sheet. So each
entry in CUES below is a list of *layers*, where a layer says which source to
use and how to trim, retune, filter, delay and weight it. The layers are added
together, evened out in loudness, and stored as 16-bit samples.

Nobody can hear a build, so new sounds are held to the loudness the game was
last balanced at by ear. See BALANCE before changing a level.

The prefix of a source's name says where it comes from:

    freesound/...  CC0 recordings from Freesound      assets/source/sounds/freesound
    <pack>/...     CC0 packs from OpenGameArt         assets/source/sounds/<pack>
    kenney/...     CC0 effects by Kenney              assets/source/kenney
    voices/...     lines made by pack_voices.py       assets/source/voices
    synth/...      shapes calculated in this file     (see SYNTHS)

Origins, licences and checksums are in assets/sounds.json and
assets/licenses/README.md.

Clips that share a stem and end in _0, _1, _2... are variants. The Rust mixer
finds them by name and avoids playing the same one twice in a row, which is
what stops footsteps from sounding like a machine.

Bank format (little endian)
---------------------------
    b"NSB1", u32 clip count
    per clip: 24-byte zero-padded name, u32 sample rate, u32 first sample, u32 length
    all samples, signed 16-bit mono
"""
from array import array
from functools import cache
import math
from pathlib import Path
import random
import struct
import subprocess
import sys

from fetch_assets import ROOT, fetch

# Working rate for one-shot effects, and the rate they are stored at.
RATE = 44100


def L(source, level, speed=1.0, delay=0, low=None, high=None, start=None, length=None, fade=23,
      rise=0, end=None, reverse=False):
    """Describe one layer.

    level   loudness relative to the other layers in the same sound
    speed   playback rate. Below 1 is lower and longer, above 1 higher and shorter
    delay   milliseconds after the sound begins
    low     low-pass cutoff in Hz: keeps what is below, making a sound duller
    high    high-pass cutoff in Hz: keeps what is above, removing rumble
    start   milliseconds to skip in the source. None finds the first audible moment
    length  milliseconds to keep. None keeps everything
    fade    milliseconds of fade-out, so a trimmed tail doesn't end in a click
    rise    milliseconds of fade-in, to slide a sound in under another one
    end     playback rate reached by the end. Lower than speed winds a machine down
    reverse play the trimmed piece backwards, so its tail becomes a swell
    """
    return dict(source=source, level=level, speed=speed, delay=delay, low=low, high=high,
                start=start, length=length, fade=fade, rise=rise, end=end, reverse=reverse)


# --- Effects ---------------------------------------------------------------

CUES = {
    # Teleport. Air is sucked in, then slaps shut where the player was: a dull
    # snap, a push of wind, and last a few sparks and specks of glass.
    "glitch_0": [
        L("freesound/bamboo_swing_3", .5, 1.3, start=88, length=110, low=5000, rise=20, fade=4, reverse=True),
        L("freesound/balloon_4", 1, .62, 62, start=38, length=45, low=2600, fade=30),
        L("freesound/deep_thumps", .5, 1.5, 58, start=262, length=420, low=420, fade=300),
        L("freesound/decompression", .35, .8, 66, start=98, length=330, low=4500, fade=240),
        L("freesound/wing_flap", .5, .75, 80, start=70, length=330, low=3000, rise=20, fade=220),
        L("freesound/air_burst", .75, .8, 68, start=52, length=300, high=600, low=8000, fade=230),
        L("freesound/welding_sparks", .2, 1, 110, start=120, length=360, high=3500, fade=260),
        L("break75/bfh1_glass_falling_03", .07, 1.1, 210, high=4000, length=330, fade=240),
    ],
    "glitch_1": [
        L("freesound/bamboo_swing_1", .5, 1.25, start=88, length=110, low=5000, rise=20, fade=4, reverse=True),
        L("freesound/balloon_1", 1, .6, 62, length=45, low=2600, fade=30),
        L("freesound/deep_thumps", .5, 1.4, 58, start=3127, length=420, low=420, fade=300),
        L("freesound/decompression", .35, .72, 66, start=98, length=330, low=4500, fade=240),
        L("freesound/bamboo_swing_3", .5, .6, 80, start=40, length=250, low=3000, rise=20, fade=160),
        L("freesound/air_burst", .75, .74, 68, start=52, length=300, high=600, low=8000, fade=230),
        L("freesound/welding_sparks", .2, 1, 100, start=945, length=360, high=3500, fade=260),
        L("break75/bfh1_glass_falling_04", .07, 1.1, 200, high=4000, length=330, fade=240),
    ],
    "glitch_2": [
        L("freesound/bamboo_swing_2", .5, 1.3, start=95, length=110, low=5000, rise=20, fade=4, reverse=True),
        L("freesound/balloon_4", 1, .55, 62, start=38, length=45, low=2600, fade=30),
        L("freesound/deep_thumps", .5, 1.5, 58, start=6037, length=420, low=420, fade=300),
        L("freesound/decompression", .35, .88, 66, start=98, length=330, low=4500, fade=240),
        L("freesound/wing_flap", .5, .65, 80, start=70, length=330, low=2800, rise=20, fade=220),
        L("freesound/air_burst", .75, .86, 68, start=52, length=300, high=600, low=8000, fade=230),
        L("freesound/welding_sparks", .2, 1, 120, start=1570, length=360, high=3500, fade=260),
        L("break75/bfh1_glass_falling_01", .07, 1.1, 230, high=4000, length=330, fade=240),
    ],
    # Dart launcher: a burst of compressed air, the piston that drives it, and
    # the next round clicking into place.
    "vector_0": [
        L("freesound/nail_gun", 1, .9, start=0, low=6500, fade=120),
        L("freesound/air_burst", .55, 1.1, start=52, length=300, high=500, low=9000, fade=180),
        L("freesound/bullet_load", .5, .9, 85, start=125, fade=60),
    ],
    "vector_1": [
        L("freesound/nail_gun", 1, .84, start=0, low=6000, fade=120),
        L("freesound/air_burst", .55, 1, start=52, length=290, high=500, low=8500, fade=180),
        L("freesound/hose_coupler", .45, 1, 95, start=2, length=120, fade=80),
    ],
    "vector_2": [
        L("freesound/nail_gun", 1, .96, start=0, low=6500, fade=120),
        L("freesound/air_burst", .55, 1.18, start=52, length=310, high=450, low=9000, fade=180),
        L("freesound/staple_gun", .5, .9, 80, start=303, length=120, fade=80),
    ],
    "razor_0": [
        L("freesound/sword_move_1", 1, 1, length=330, fade=150),
        L("freesound/bamboo_swing_1", .6, .8, start=30, low=5000, fade=80, high=250),
        L("freesound/blade_11", .38, 1, 30, start=0, length=200, high=1500, fade=130),
    ],
    "razor_1": [
        L("freesound/sword_move_2", 1, 1.12, length=330, fade=150, high=350),
        L("freesound/bamboo_swing_2", .6, .85, start=30, low=5000, fade=80, high=250),
        L("freesound/blade_12", .38, 1, 30, start=130, length=210, high=1500, fade=130),
    ],
    "razor_2": [
        L("freesound/sword_move_3", 1, 1.08, length=330, fade=150, high=350),
        L("freesound/bamboo_swing_3", .6, .8, start=30, low=5000, fade=80, high=250),
        L("freesound/blade_11", .38, .9, 30, start=0, length=200, high=1500, fade=130),
    ],
    # The blade arrives just after the swing, so the sound starts 52 ms late.
    "contact_0": [
        L("freesound/melon_stabs", 1, .9, 52, start=278, length=170, low=5000, fade=80, high=120),
        L("freesound/fist_kick_1", .25, .9, 52, start=78, length=200, low=700, fade=120),
        L("freesound/splat", .45, .85, 60, start=5, length=220, low=2600, fade=140),
    ],
    "contact_1": [
        L("freesound/melon_stabs", 1, .88, 52, start=703, length=170, low=5000, fade=80, high=120),
        L("freesound/fist_kick_2", .25, .9, 52, start=28, length=200, low=700, fade=120),
        L("freesound/splat", .45, .75, 60, start=5, length=220, low=2400, fade=140),
    ],
    "contact_2": [
        L("freesound/melon_stabs", 1, .92, 52, start=953, length=170, low=5000, fade=80, high=120),
        L("freesound/fist_kick_1", .25, .8, 52, start=78, length=200, low=700, fade=120),
        L("freesound/splat", .45, .8, 60, start=5, length=220, low=2500, fade=140),
    ],
    # Gunshot: a sharp crack from one recording, the room answering from another.
    "guard_0": [
        L("freesound/range_single_shots", 1, .95, start=438, length=180, fade=110),
        L("freesound/range_shots", .35, .95, start=158, length=650, low=7000, fade=420),
        L("freesound/deep_thumps", .4, 1.9, start=262, length=300, low=300, fade=200),
    ],
    "guard_1": [
        L("freesound/range_single_shots", 1, .95, start=733, length=180, fade=110),
        L("freesound/range_shots", .35, .95, start=1443, length=650, low=7000, fade=420),
        L("freesound/deep_thumps", .4, 1.9, start=3127, length=300, low=300, fade=200),
    ],
    "guard_2": [
        L("freesound/range_single_shots", 1, .95, start=933, length=180, fade=110),
        L("freesound/range_shots", .35, .95, start=2533, length=650, low=7000, fade=420),
        L("freesound/deep_thumps", .4, 1.9, start=6037, length=300, low=300, fade=200),
    ],
    "guard_3": [
        L("freesound/range_single_shots", 1, .95, start=1588, length=180, fade=110),
        L("freesound/range_shots", .35, .95, start=3683, length=650, low=7000, fade=420),
        L("freesound/deep_thumps", .4, 1.9, start=262, length=300, low=300, fade=200),
    ],
    # A wind-up noisemaker: old office machinery and a ratchet running down.
    "lure_0": [
        L("freesound/adding_machine", 1, 1, start=172, length=430, low=6000, fade=90),
        L("freesound/ratchet", .6, 1, 20, start=130, low=5000, fade=60),
        L("freesound/metal_taps", .4, 1, 0, start=12, length=200, low=4500, fade=120),
    ],
    "lure_1": [
        L("freesound/adding_machine", 1, .94, start=172, length=430, low=6000, fade=90),
        L("freesound/ratchet", .6, .93, 45, start=130, low=5000, fade=60),
        L("freesound/metal_taps", .4, 1, 0, start=572, length=200, low=4500, fade=120),
    ],
    # Small switches and keys under a thumb.
    "switch_0": [L("freesound/drill_switch", 1, 1, start=66, length=120, fade=70)],
    "switch_1": [L("freesound/bike_click", 1, 1, start=62, length=180, fade=70)],
    "switch_2": [L("freesound/flash_switches", 1, 1, length=140, fade=70)],
    # Current thrown through old wiring: a heavy relay slams, the transformer
    # surges, and the floor feels it.
    "power_0": [
        L("freesound/gym_lights", .8, .95, start=7136, length=520, low=6000, fade=420, high=90),
        L("freesound/drill_switch", 1, .75, 2, start=66, length=140, low=7000, fade=100),
        L("freesound/metal_door", .8, 1.5, 6, start=318, length=380, high=250, low=4500, fade=300),
        L("freesound/hose_generator", .4, .8, 20, start=465, length=420, low=1400, rise=60, fade=330),
        L("freesound/deep_thumps", .35, 1.3, 4, start=262, length=420, low=260, fade=300),
        L("freesound/bamboo_swing_3", .15, .5, 0, low=2200, fade=120),
    ],
    "power_1": [
        L("freesound/gym_lights", .8, .88, start=7136, length=500, low=5600, fade=400, high=90),
        L("freesound/drill_switch", 1, .68, 2, start=66, length=140, low=7000, fade=100),
        L("freesound/metal_door", .8, 1.4, 6, start=318, length=380, high=250, low=4500, fade=300),
        L("freesound/hose_generator", .4, .75, 20, start=665, length=420, low=1300, rise=60, fade=330),
        L("freesound/deep_thumps", .35, 1.2, 4, start=3127, length=420, low=260, fade=300),
        L("freesound/bamboo_swing_1", .15, .5, 0, low=2200, fade=120),
    ],
}

# Loudness each replaced sound had when the game was last balanced by ear, in
# LUFS (see perceived()). New recordings are brought to the same level, so the
# gains in src/audio/cues.rs stay right. Clips not listed keep the older rule.
BALANCE = {
    "glitch": -13.3, "vector": -13.3, "razor": -13., "contact": -18.6, "guard": -14.8, "lure": -19.7,
    "switch": -24.5, "power": -15.5, "thud": -22.7, "slide": -19.4, "mantle": -20.2, "parry": -15.6,
    "hurt": -21.1, "pickup": -18.4, "objective": -15., "denied": -22.5, "overclock_on": -15.9,
    "overclock_off": -16.2, "blackout_on": -18.6, "blackout_off": -19.4, "body": -21.2,
    "honk": -14., "chirp": -17., "douse": -20., "kindle": -23., "ignite": -17., "powder": -15.5, "puff": -21., "loop_fire": -27., "loop_bell": -18., "loop_shower": -24., "loop_tape": -24., "door_open": -15.8, "door_shut": -17.6, "lift_go": -17.4, "lift_stop": -17.2, "breaker_on": -16.2,
    "breaker_off": -17.9, "alarm": -14.3, "glass": -16.5, "blast": -20.6, "spark": -15.7,
}

# Player footsteps, one set per Floor. The same six stone recordings underlie
# the hard floors so the player's shoes stay recognisable as the floor changes.
STONE = [f"fantozzi/Fantozzi-Stone{side}{i}" for i in (1, 2, 3) for side in "LR"]
SAND = [f"fantozzi/Fantozzi-Sand{side}{i}" for i in (1, 2) for side in "LR"]
RINGS = ["sfx100/metal_03", "sfx100/metal_01", "sfx100/metal_05", "sfx100/metal_04"]
WET = ["water40/splash_15", "water40/splash_06", "water40/splash_14", "water40/splash_08"]
SHARDS = ["break75/bfh1_glass_falling_01", "break75/bfh1_glass_falling_03", "break75/bfh1_glass_falling_04"]
for i, step in enumerate(STONE):
    CUES[f"step_stone_{i}"] = [L(step, 1, .94, low=5200)]
for i, ring in enumerate(RINGS):
    # A low resonance under the shoe says "hollow deck" without a loud clang.
    CUES[f"step_metal_{i}"] = [L(STONE[i], .8, .9, low=3800), L(ring, .42, .8 + .06 * i, low=2600, length=260, fade=120)]
for i, step in enumerate(SAND):
    # Carpet swallows the highs. What is left is a soft brush and a thump.
    CUES[f"step_carpet_{i}"] = [L(step, .8, .8, low=950), L("synth/thump", .5, 1.1 + .07 * i)]
for i, wet in enumerate(WET):
    CUES[f"step_water_{i}"] = [L(STONE[i], .35, .85, low=1500), L(wet, .9, .95, low=6500, length=330, fade=90)]
for i, shard in enumerate(SHARDS):
    CUES[f"step_glass_{i}"] = [L(STONE[i + 1], .7, .95, low=4500), L(shard, .55, 1.15, high=1800, length=260, fade=80)]

# Rats: a real one, squeak by squeak, and claws on a hard floor. The claws are
# chalk on a blackboard, which is about as pleasant.
for i, (start, length) in enumerate([(6380, 170), (6900, 170), (7390, 640), (9360, 640), (3930, 160)]):
    CUES[f"squeak_{i}"] = [L("freesound/rat_squeak", 1, 1, start=start, length=length, high=1100, rise=8, fade=50)]
CUES["squeak_5"] = [L("freesound/rat_angry", 1, 1.05, start=600, length=430, high=900, rise=15, fade=140)]
for i, start in enumerate((440, 1935, 3183)):
    CUES[f"patter_{i}"] = [L("freesound/chalk_scribble", 1, 1.9, start=start, length=1500, high=1300, low=9000, fade=350)]

# The Retriever. Somebody howling like a werewolf, dropped by a third so that no
# throat could do it, with a growling machine underneath.
CUES["howl_0"] = [
    L("freesound/werewolf_howl", 1, .72, start=350, length=2700, high=120, low=5200, rise=60, fade=900),
    L("freesound/robot_growl", .55, .62, start=180, length=1150, low=1500, delay=250, fade=300),
]
for i, (start, length) in enumerate([(210, 1050), (2300, 850), (4000, 1000)]):
    CUES[f"snarl_{i}"] = [
        L("freesound/robot_growl", 1, .82, start=start, length=length, low=3800, rise=20, fade=220),
        L("freesound/slow_growl", .7, .9 + .1 * i, start=320, length=900, low=2400, rise=40, fade=300),
    ]
for i, (start, length) in enumerate([(640, 900), (1640, 1250), (2980, 950), (4020, 960)]):
    CUES[f"sniff_{i}"] = [L("freesound/snarl_sniffle", 1, .86, start=start, length=length, high=180, rise=30, fade=200)]
CUES["sniff_4"] = [L("freesound/dog_sniffing", 1, .74, start=1500, length=900, high=220, low=6000, rise=20, fade=180)]
# Adhesive rounds bursting and letting go again, and the reel of the grapple.
CUES["glue_0"] = [L("freesound/wet_splat", 1, .85), L("synth/thump", .4, .9)]
CUES["unglue_0"] = [L("freesound/quick_rip", 1, .9, start=330, length=300, fade=60)]
CUES["reel_0"] = [L("freesound/toy_ratchet", 1, 2.7, start=500, length=2600, high=300, rise=10, fade=150)]

CUES |= {
    # A bottle bursting on stone. Smaller and brighter than a window pane.
    "bottle_0": [L("freesound/bottle_break", 1, 1, start=5, length=540, fade=120)],
    "bottle_1": [L("freesound/breaking_glass", 1, 1.05, start=0, length=950, fade=420)],
    "bottle_2": [L("freesound/bottle_smash", 1, 1, start=725, length=900, fade=350)],
    "bottle_3": [L("freesound/breaking_glass", 1, 1.12, start=4115, length=950, fade=420)],
    # A bottle set down, or knocked against something without breaking.
    "clink_0": [L("freesound/bottle_on_table", 1, 1, start=20, length=420, low=9000, fade=250)],
    "clink_1": [L("freesound/bottle_on_wood", 1, 1.1, start=720, length=130, low=9000, fade=60)],
    "clink_2": [L("freesound/bottle_on_wood", 1, 1.15, start=1050, length=420, low=9000, fade=250)],
    # An empty can: a thin ring, then the thin sheet giving way.
    "can_0": [L("freesound/can_hit", 1, .95, start=12, fade=90), L("freesound/can_crinkle", .35, 1.2, 15, start=85, length=110, fade=60)],
    "can_1": [L("freesound/can_hit", 1, 1.12, start=12, fade=90), L("freesound/can_taps", .5, 1.1, 40, start=300, length=170, fade=90)],
    "can_2": [L("freesound/can_taps", .8, 1.2, start=500, length=200, fade=90), L("freesound/can_hit", .7, 1.3, 10, start=12, fade=80)],
    "can_3": [L("freesound/can_hit", 1, 1.04, start=12, fade=90), L("freesound/can_crinkle", .3, 1.35, 20, start=705, length=120, fade=60)],
    # An arm swinging, and nothing in the hand any more.
    "toss_0": [L("freesound/bamboo_swing_1", 1, .85, low=4500, fade=60), L("kenney/cloth2", .5, 1, low=4000)],
    "toss_1": [L("freesound/bamboo_swing_3", 1, .85, low=4500, fade=60), L("kenney/cloth2", .5, .92, low=4000)],
    # Coals under a wet sack, and somebody blowing them alight again.
    "douse_0": [
        L("freesound/water_on_hot_pan", 1, .9, start=1650, length=2600, low=8000, fade=1900),
        L("freesound/can_hit", .3, .5, 0, start=12, low=3500, fade=90),
    ],
    # The horn of a parked car, one blow of it with the echo of the street. A cover
    # lies over the car, so nothing of it is sharp.
    "honk_0": [L("freesound/car_alarm", 1, 1, start=655, length=650, low=5200, fade=160)],
    "honk_1": [L("freesound/car_alarm", 1, 1, start=1318, length=650, low=5200, fade=160)],
    # The same horn, twice and short: silenced.
    "chirp_0": [
        L("freesound/car_alarm", 1, 1, start=655, length=95, low=5200, fade=40),
        L("freesound/car_alarm", 1, 1, 190, start=655, length=95, low=5200, fade=60),
    ],
    "kindle_0": [
        L("freesound/fire_oven", 1, .8, start=2000, length=1500, low=7000, fade=900),
        L("freesound/bamboo_swing_1", .5, .5, 60, low=900, fade=200),
    ],
    # Something going up in flames: gas catching, and the deep breath of a big fire.
    "ignite_0": [
        L("freesound/gas_whoosh", 1, .85, start=1290, length=900, low=6500, rise=10, fade=600),
        L("freesound/fire_whoosh", .7, 1, 30, start=180, length=1100, low=1800, rise=60, fade=800),
    ],
    "ignite_1": [
        L("freesound/gas_whoosh", 1, .72, start=1290, length=900, low=5500, rise=10, fade=600),
        L("freesound/fire_whoosh", .8, 1.15, 20, start=1500, length=1100, low=1800, rise=80, fade=800),
    ],
    # A fire extinguisher bursting: the shell gives way, then everything comes out at once.
    "powder_0": [
        L("freesound/can_hit", .6, .5, 0, start=12, low=5000, fade=90),
        L("freesound/extinguisher", 1, .85, 10, start=420, length=1700, low=8000, fade=1200),
        L("freesound/deep_thumps", .4, 1.4, 0, start=262, length=420, low=420, fade=300),
    ],
    # The same thing used the way it is meant to be, in short puffs.
    "puff_0": [L("freesound/extinguisher", 1, 1, start=2100, length=420, low=7500, rise=25, fade=260)],
    "puff_1": [L("freesound/extinguisher", 1, .93, start=5200, length=460, low=7500, rise=25, fade=280)],
    # A drink from a vending machine: the coin, the buttons, and the can on its way down.
    "vend_0": [
        L("freesound/vending", .8, 1, start=90, length=480, low=9000, fade=120),
        L("freesound/vending", .5, 1, 560, start=960, length=500, low=9000, rise=20, fade=120),
        L("freesound/vending", 1, 1, 1050, start=3560, length=2700, low=9000, rise=20, fade=700),
    ],
    # The same machine being kicked: the door, and everything inside it jumping.
    "dent_0": [
        L("sfx100/metal_07", .8, .8, low=3200),
        L("freesound/vending_2", .9, 1, 30, start=3650, length=900, low=7000, fade=400),
        L("freesound/fist_kick_1", .5, .7, start=76, length=260, low=700, fade=180),
    ],
    "dent_1": [
        L("sfx100/metal_07", .8, .72, low=2800),
        L("freesound/vending_2", .9, .92, 30, start=4300, length=900, low=7000, fade=400),
        L("freesound/fist_kick_2", .5, .75, start=28, length=260, low=700, fade=180),
    ],
    # A steel rope under load, cut: the string goes first, then the loose end whips back.
    "snap_0": [
        L("freesound/string_twang", 1, .52, length=700, low=5200, fade=500),
        L("sfx100/metal_07", .6, 1.5, low=6500),
        L("freesound/steel_chain_drop", .5, 1.15, 90, low=8000, fade=200),
    ],
    "snap_1": [
        L("freesound/string_twang", 1, .44, length=620, low=4600, fade=450),
        L("sfx100/metal_07", .6, 1.35, low=6000),
        L("freesound/chain_on_wood", .6, .9, 70, low=8000, fade=150),
    ],
    # The same rope complaining at the end of a swing.
    "creak_0": [
        L("freesound/chandelier_swing", 1, .8, start=0, length=900, low=6000, rise=30, fade=350),
        L("freesound/iron_gate", .35, .7, 60, start=300, length=650, low=2600, rise=90, fade=400),
    ],
    "creak_1": [
        L("freesound/chandelier_swing", 1, .74, start=900, length=950, low=6000, rise=40, fade=400),
        L("freesound/iron_gate", .35, .62, 40, start=1250, length=600, low=2400, rise=90, fade=380),
    ],
    "creak_2": [
        L("freesound/iron_gate", 1, .66, start=2050, length=800, low=2800, rise=120, fade=500),
        L("freesound/chandelier_swing", .6, .7, 40, start=1900, length=900, low=5000, rise=40, fade=400),
    ],
    # What comes down at the end of it: a pallet of crates, a lump of scrap, and a great
    # deal of glass. Each with the floor underneath.
    "wreck_cargo_0": [
        L("freesound/plank_chain_smash", 1, .8, low=9000, fade=900),
        L("freesound/steel_junk_drop", .5, .8, 70, low=7000, fade=250),
        L("synth/thump", .9, .6),
        L("freesound/chain_on_wood", .35, .85, 420, low=7000, fade=150),
    ],
    "wreck_scrap_0": [
        L("freesound/steel_junk_drop", 1, .62, low=8000, fade=300),
        L("metal100/metal_slam_01", .9, .7),
        L("freesound/steel_chain_drop", .7, .7, 160, low=8000, fade=300),
        L("metal100/metal_falling_01", .5, .8, 220),
        L("synth/thump", 1, .55),
    ],
    "wreck_glass_0": [
        L("freesound/printer_smash", 1, .86, length=3200, low=11000, fade=1100),
        L("freesound/steel_junk_drop", .45, .75, 40, low=6500, fade=250),
        L("synth/thump", .7, .65),
    ],
    # A steam pipe giving way.
    "burst_0": [
        L("freesound/air_hiss", 1, .8, start=0, length=1600, low=9000, fade=900),
        L("freesound/deep_thumps", .5, 1.3, 0, start=262, length=420, low=420, fade=300),
        L("freesound/can_hit", .4, .6, 0, start=12, low=5000, fade=90),
    ],
    # Weight of a body arriving. Played under a footstep for Land.
    "thud_0": [
        L("break75/bfh1_hit_02", 1, .9, low=900),
        L("freesound/fist_kick_1", .6, .8, start=76, length=260, low=600, fade=180),
    ],
    "thud_1": [
        L("break75/bfh1_hit_07", 1, .85, low=900),
        L("freesound/fist_kick_2", .6, .85, start=28, length=260, low=600, fade=180),
    ],
    # Cloth and boots dragged over concrete.
    "slide": [
        L("freesound/hand_slides", .8, .5, start=705, length=270, low=6000, fade=150),
        L("freesound/hand_slides", .6, .42, 230, start=2290, length=300, low=5000, rise=60, fade=160),
        L("freesound/cloth_slide", .6, .8, start=1765, length=560, low=5000, fade=300),
        L("fantozzi/Fantozzi-SandL1", .8, .5, low=2600, fade=200),
        L("fantozzi/Fantozzi-SandR1", .6, .45, 180, low=2200, fade=250),
    ],
    # Hands find the ledge, then gear and boots follow.
    "mantle_0": [
        L("kenney/cloth2", 1, .95, low=4500),
        L("freesound/bag_movement", .7, .95, 40, start=150, length=330, low=5000, fade=150),
        L("fantozzi/Fantozzi-StoneL2", .6, .75, 90, low=2200),
        L("freesound/fist_kick_1", .35, .9, 95, start=76, length=220, low=500, fade=150),
    ],
    "mantle_1": [
        L("kenney/cloth2", 1, .84, low=4200),
        L("freesound/bag_movement", .7, .85, 60, start=150, length=330, low=5000, fade=150),
        L("fantozzi/Fantozzi-StoneR3", .6, .72, 120, low=2200),
        L("freesound/fist_kick_2", .35, .9, 125, start=28, length=220, low=500, fade=150),
    ],
    # Steel on steel, with the shock felt in the arms.
    "parry_0": [
        L("freesound/sword_clash_12", 1, .88, length=850, low=6500, fade=600),
        L("freesound/fist_kick_1", .4, 1, start=76, length=200, low=600, fade=140),
    ],
    "parry_1": [
        L("freesound/sword_clash_46", 1, .88, length=850, low=6500, fade=600),
        L("freesound/fist_kick_2", .4, 1, start=28, length=200, low=600, fade=140),
    ],
    "parry_2": [
        L("freesound/sword_clash_38", 1, .88, length=850, low=6500, fade=600),
        L("freesound/fist_kick_1", .4, .9, start=76, length=200, low=600, fade=140),
    ],
    "parry_3": [
        L("freesound/sword_clash_22", 1, .88, length=850, low=6500, fade=600),
        L("freesound/fist_kick_2", .4, .9, start=28, length=200, low=600, fade=140),
    ],
    "hurt_0": [
        L("freesound/glove_punch", 1, .9, length=170, low=3000, fade=60),
        L("freesound/fist_kick_1", .4, .9, start=76, length=260, low=900, fade=180),
        L("strain/slightscream-08", .9, .96, 25, low=4000),
    ],
    "hurt_1": [
        L("freesound/glove_punch", 1, .8, length=170, low=3000, fade=60),
        L("freesound/fist_kick_2", .4, .9, start=28, length=260, low=900, fade=180),
        L("strain/slightscream-11", .9, .96, 25, low=4000),
    ],
    "hurt_2": [
        L("freesound/glove_punch", 1, .85, length=170, low=3000, fade=60),
        L("freesound/fist_kick_1", .4, .8, start=76, length=260, low=900, fade=180),
        L("strain/slightscream-01", .9, .96, 25, low=4000),
    ],
    # Something small lifted and dropped into a bag.
    "pickup_0": [
        L("freesound/phone_pick_up", .8, 1, start=25, length=150, low=8000, fade=90),
        L("freesound/bag_movement", .9, 1, 50, start=150, length=330, low=7000, fade=160),
    ],
    "pickup_1": [
        L("freesound/charger_insert", .5, .9, start=417, length=70, low=7000, fade=20),
        L("freesound/bag_movement", .9, .9, 40, start=150, length=330, low=6500, fade=160),
    ],
    "pickup_2": [
        L("freesound/phone_hang_up", .7, 1.05, start=205, length=120, low=8000, fade=80),
        L("freesound/cloth_slide", .8, 1, 30, start=1720, length=330, low=6500, fade=180),
    ],
    # A relay settles and one soft bowl is struck. The notes D, A and D are taken
    # from the score's home chord.
    "objective": [
        L("freesound/bike_click", .25, .7, start=62, length=150, low=3500, fade=60),
        L("freesound/singing_bowl", .5, 1.209, 25, start=43, length=2200, low=900, fade=1800),
        L("freesound/singing_bowl", .7, 1.613, 40, start=43, length=2700, high=350, low=2200, fade=2300),
        L("freesound/singing_bowl", .2, .806, 25, start=43, length=1500, low=600, fade=1300),
    ],
    # A dead key and a bolt that does not move.
    "denied_0": [
        L("freesound/bike_click", .5, .6, start=62, length=160, low=2500, fade=80),
        L("freesound/lock_rattle", .8, .75, 20, start=112, length=250, low=2200, fade=100),
        L("freesound/phone_hang_up", .7, .6, start=205, length=120, low=900, fade=80),
    ],
    "denied_1": [
        L("freesound/bike_click", .5, .55, start=62, length=160, low=2500, fade=80),
        L("freesound/lock_rattle", .8, .68, 15, start=112, length=250, low=2200, fade=100),
        L("freesound/phone_hang_up", .7, .55, start=132, length=130, low=900, fade=80),
    ],
    # Overclock drags the world down on the way in: a relay slams and every
    # motor nearby slows to a groan. On the way out they spin back up.
    "overclock_on": [
        L("freesound/gym_lights", .7, .8, start=7136, length=450, low=4000, fade=350),
        L("freesound/hose_generator", .7, 1.7, 10, start=600, length=1400, low=1800, rise=20, fade=500, end=.2),
        L("freesound/ventilation_off", .6, 1.4, 10, start=5600, length=1200, low=3000, rise=30, fade=600, end=.2),
        L("freesound/deep_thumps", .9, .8, start=3127, length=900, low=300, fade=700),
        L("freesound/inhale", .25, .8, 60, start=360, length=1000, low=2600, fade=500, reverse=True),
    ],
    "overclock_off": [
        L("freesound/hose_generator", .7, .3, start=600, length=400, low=2600, rise=60, fade=40, end=1.7),
        L("freesound/bamboo_swing_3", .5, .5, 210, start=95, length=105, low=4000, rise=100, fade=4, reverse=True),
        L("freesound/decompression", .8, .8, 405, start=98, length=300, low=4500, fade=220),
        L("freesound/deep_thumps", .8, 1.2, 405, start=262, length=420, low=350, fade=300),
        L("freesound/drill_switch", .25, .7, start=66, length=140, low=4000, fade=90),
    ],
    # The lights go, and the player's ears with them, as if pushed under water.
    "blackout_on": [
        L("freesound/drill_switch", .3, .6, start=66, length=140, low=3000, fade=90),
        L("freesound/submerge", .8, .9, 10, start=450, length=800, low=1400, high=70, fade=500),
        L("freesound/hydrophone_drain", .5, .75, 20, start=130, length=700, low=900, rise=20, fade=600),
        L("freesound/deep_thumps", .8, .9, 15, start=3127, length=700, low=240, fade=500),
    ],
    "blackout_off": [
        L("freesound/inhale", .4, 1.4, start=360, length=620, low=3500, fade=120),
        L("freesound/submerge", .4, 1.2, 60, start=800, length=600, low=3000, high=120, fade=300),
        L("freesound/deep_thumps", .6, 1.2, 330, start=6037, length=380, low=350, fade=280),
        L("freesound/drill_switch", .4, .75, 330, start=66, length=140, low=3500, fade=90),
    ],

    # Crash is chosen by index as the impact gets heavier.
    "crash_0": [L("sfx100/metal_07", 1, 1, low=5000), L("sfx100/slam_06", .5, 1.1)],
    "crash_1": [L("metal100/misc_06", 1), L("metal100/metal_slam_01", .7), L("break75/bfh1_metal_falling_02", .3, .9, 60)],
    "crash_2": [
        L("sfx100/metal_08", 1, .82),
        L("metal100/metal_slam_01", .9, .75),
        L("synth/thump", 1, .6),
        L("metal100/metal_falling_01", .35, .9, 90),
    ],
    "splash_0": [L("water40/splash_04", 1, .9), L("water40/splash_07", .6)],
    "splash_1": [L("water40/splash_08", 1, .75), L("water40/splash_11", .6, .9)],
    "splash_2": [L("water40/splash_01", 1, .8), L("water40/splash_13", .7, .8)],
    # A body going down: a dull hit, a smaller second contact, gear rattling.
    "body_0": [
        L("freesound/body_thump", 1, .9, start=366, length=600, low=2200, fade=200),
        L("kenney/cloth2", .5, .8, 20, low=2500),
        L("freesound/fist_kick_1", .6, .7, start=76, length=260, low=400, fade=180),
        L("freesound/climbing_gear", .1, .9, 60, start=3950, length=600, high=900, fade=300),
    ],
    "body_1": [
        L("freesound/carpet_fall", 1, .85, start=240, length=260, low=2200, fade=120),
        L("kenney/cloth2", .5, .75, 15, low=2500),
        L("freesound/ground_thump", .6, .85, 230, start=541, length=300, low=1500, fade=200),
        L("freesound/climbing_gear", .1, .85, 50, start=4450, length=600, high=900, fade=300),
    ],
    "body_2": [
        L("freesound/body_fall_2", 1, .85, start=482, length=420, low=1800, fade=120),
        L("freesound/body_fall_4", .5, .8, 240, start=482, length=260, low=1200, fade=100),
        L("kenney/cloth2", .4, .7, 10, low=2500),
        L("freesound/climbing_gear", .1, .9, 80, start=5200, length=600, high=900, fade=300),
    ],

    # Doors take about 0.4 s to travel: compressed air lets go, a motor pulls
    # the leaf along, and it lands against its stop.
    "door_open_0": [
        L("freesound/train_door", .8, 1, start=226, length=480, high=250, low=8000, fade=200),
        L("freesound/machine_shift_1", .5, 1.1, 20, start=260, length=420, low=3500, rise=60, fade=150),
        L("sfx100v2/sfx100v2_door_03", .7, 1.1, 350, low=2200),
    ],
    "door_open_1": [
        L("freesound/train_door", .8, 1.08, start=226, length=480, high=250, low=8000, fade=200),
        L("freesound/machine_shift_2", .5, 1.15, 20, start=300, length=430, low=3500, rise=60, fade=150),
        L("sfx100/door_close_03", .7, 1.1, 340, low=2200),
    ],
    "door_shut_0": [
        L("freesound/train_door", .35, 1, start=226, length=60, high=250, low=8000, fade=40),
        L("freesound/machine_shift_3", .45, 1, start=760, length=370, low=3500, rise=30, fade=60),
        L("freesound/metal_door", 1, 1.1, 340, start=318, length=560, low=3000, fade=350),
        L("freesound/train_door", .3, .8, 400, start=520, length=300, low=5000, high=300, fade=220),
    ],
    "door_shut_1": [
        L("freesound/train_door", .35, 1, start=226, length=60, high=250, low=8000, fade=40),
        L("freesound/machine_shift_1", .45, .95, start=400, length=350, low=3500, rise=30, fade=60),
        L("freesound/metal_door", 1, 1.2, 330, start=318, length=560, low=3000, fade=350),
        L("freesound/elevator_door", .5, .9, 330, start=3560, length=260, low=4000, fade=160),
        L("freesound/train_door", .3, .85, 390, start=520, length=300, low=5000, high=300, fade=220),
    ],
    # The hoist's contactor, the drum taking up the load, and the car landing.
    "lift_go": [
        L("freesound/hand_crane_switch", .8, .85, start=1503, length=750, low=5000, fade=450),
        L("freesound/crane_roll", .7, .85, 80, start=1150, length=1000, low=2200, rise=350, fade=450),
        L("freesound/metal_door", .4, .8, 20, start=318, length=400, low=900, fade=300),
    ],
    "lift_stop": [
        L("freesound/crane_roll", .6, 1, start=1500, length=420, low=2400, rise=30, fade=150, end=.45),
        L("freesound/crane_bang", 1, .85, 520, start=248, length=430, low=2200, fade=300),
        L("freesound/metal_door", .5, .75, 530, start=318, length=500, low=1200, fade=350),
    ],
    # Main breaker: the handle is thrown, contacts slam and the transformer
    # takes the load, or lets it go and winds down.
    "breaker_on": [
        L("freesound/gym_lights", 1, .92, start=7136, length=900, low=7000, fade=700),
        L("freesound/metal_door", .8, 1.3, start=318, length=420, low=4500, fade=300),
        L("freesound/hose_generator", .5, .6, 110, start=465, length=800, low=1500, rise=100, fade=700, end=1),
        L("freesound/welding_sparks", .2, 1, 15, start=760, length=380, high=1500, fade=200),
    ],
    "breaker_off": [
        L("freesound/hose_generator", .8, .9, start=3092, length=420, low=6000, fade=250),
        L("freesound/metal_door", .8, 1.15, start=318, length=450, low=4000, fade=320),
        L("freesound/hose_generator", .45, 1, 20, start=1000, length=900, low=1500, fade=900, end=.25),
        L("freesound/ventilation_off", .4, 1, 30, start=7300, length=900, low=2500, rise=20, fade=900, end=.4),
    ],

    # Glass: the crack, the sheet letting go, then pieces landing.
    "glass_0": [
        L("freesound/glass_smashes", 1, .92, start=1194, length=800, high=180, fade=400),
        L("freesound/glass_shatter_1", .6, .9, 25, length=700, fade=300),
        L("break75/bfh1_glass_falling_02", .4, .9, 220),
    ],
    "glass_1": [
        L("freesound/glass_smashes", 1, .9, start=7850, length=800, high=180, fade=400),
        L("freesound/glass_shatter_2", .6, .9, 25, length=700, fade=250),
        L("break75/bfh1_glass_falling_04", .4, .85, 240),
        L("break75/bfh1_glass_falling_03", .3, .9, 460),
    ],
    "glass_2": [
        L("freesound/glass_smashes", 1, .95, start=10938, length=800, high=180, fade=400),
        L("freesound/glass_shatter_4", .6, .85, 25, length=600, fade=250),
        L("break75/bfh1_glass_falling_02", .4, 1, 200),
        L("break75/bfh1_glass_falling_01", .3, .9, 440),
    ],
    "glass_3": [
        L("freesound/glass_smashes", 1, .88, start=13545, length=800, high=180, fade=400),
        L("freesound/printer_smash", .5, 1, 20, start=0, length=700, high=300, fade=350),
        L("break75/bfh1_glass_falling_04", .4, .9, 230),
    ],
    # Real demolition charges, a sub hit for the chest, then rubble.
    "blast_0": [
        L("freesound/blast_ordnance", 1, .85, start=0, length=1650, fade=900),
        L("freesound/blast_ied", .5, .9, start=2033, length=1500, low=5000, fade=1000),
        L("freesound/deep_thumps", .7, .7, start=262, length=900, low=200, fade=700),
        L("break75/bfh1_falling_04", .2, .8, 260),
    ],
    "blast_1": [
        L("freesound/blast_ied", 1, .85, start=2033, length=1650, low=7000, fade=1100),
        L("freesound/blast_ordnance", .7, .75, start=0, length=1500, fade=900),
        L("freesound/deep_thumps", .7, .65, start=6037, length=900, low=200, fade=700),
        L("break75/bfh1_rock_falling_01", .25, .8, 300),
    ],
    # Electric arcs: a snap as the current jumps, a welding rod held off the
    # metal, and the crackle of a flash bulb.
    "spark_0": [
        L("freesound/welding_sparks", 1.2, .95, start=785, length=70, low=9000, fade=50),
        L("freesound/welding_sparks", 1, .95, 25, start=2470, length=420, low=9000, fade=80),
        L("freesound/flash_crackle", .5, .9, 20, start=33, length=290, fade=60),
    ],
    "spark_1": [
        L("freesound/welding_sparks", 1.2, .85, start=1615, length=80, low=9000, fade=30),
        L("freesound/welding_sparks", 1, .9, 25, start=2710, length=470, low=9000, fade=120),
        L("freesound/flash_crackle", .5, 1, 60, start=33, length=290, fade=60),
    ],
    "spark_2": [
        L("freesound/welding_sparks", 1, 1, start=3040, length=480, low=9000, fade=100),
        L("freesound/flash_crackle", .8, .8, start=33, length=290, fade=60),
    ],
    "spark_3": [
        L("freesound/welding_sparks", 1.1, .75, start=1061, length=70, low=9000, fade=50),
        L("freesound/welding_sparks", 1, .92, 15, start=4010, length=360, low=9000, fade=80),
        L("freesound/flash_crackle", .8, 1.1, start=33, length=290, fade=60),
    ],
}
# Armoured guards wear hard boots, so they never share a sample with the player.
for i, take in enumerate((3, 9, 11, 15, 18, 20, 23, 25)):
    CUES[f"boot_{i}"] = [L(f"boots/metal_steps_{take:02d}", 1, .86, low=5200), L("synth/thump", .45, 1.2)]

# --- Voices ----------------------------------------------------------------

# Helmet radio speech. Small speakers have no lows or highs, so the band is
# narrow, which also means these can be stored at a quarter of the usual rate.
RADIO_RATE = 11025
RADIO = {f"bark_{kind}_{i}": f"voices/{kind}_{i}" for i in range(3) for kind in (
    "curious", "investigate", "spotted", "lost", "search", "allclear",
    "bodyfound", "missing", "powerout", "report")}
RADIO |= {"bark_pain_0": "strain/slightscream-06", "bark_pain_1": "strain/slightscream-03",
          "bark_pain_2": "strain/slightscream-14"}

# Civilians have no helmet, so screams stay unfiltered.
CUES |= {
    "bark_scream_0": [L("scream_b/female_scream_1", 1, .97, low=7000)],
    "bark_scream_1": [L("voices/scream_1", 1, 1.12, high=250)],
    "bark_scream_2": [L("scream_c/wscream_2_0", 1, .8, low=5500)],
    "bark_scream_3": [L("scream_a/screams_0", 1, .72, low=5000, length=600)],
}

# --- Loops and long ambience -----------------------------------------------

# name: (source, stored rate, low-pass Hz, start s, length s, loops?)
# Distant sounds have already lost their highs, so a low rate costs nothing.
BEDS = {
    "loop_rain": ("water40/loop_rain", 22050, 10000, 0, None, True),
    "loop_water": ("water40/loop_water_02", 22050, 8000, 0, None, True),
    "loop_traffic": ("sfx100v2/sfx100v2_loop_highway", 11025, 4500, 0, None, True),
    "loop_fan": ("sfx100v2/sfx100v2_loop_machine_01", 22050, 8000, 0, None, True),
    "loop_steam": ("freesound/steam_leak", 22050, 9500, 2.7, 4.2, True),
    "loop_fire": ("freesound/fire_oven", 22050, 9000, .6, 15, True),
    # The bell of a fire alarm, and water from the ceiling after it.
    "loop_bell": ("freesound/ship_bell", 22050, 6000, 1.7, 2.7, True),
    "loop_shower": ("freesound/shower_running", 22050, 6500, 1, 8, True),
    # Two phrases on an electric piano, one after the other. The low rate and the
    # narrow filter make a small boombox out of a good recording.
    "loop_tape": ("freesound/rhodes_1+freesound/rhodes_2", 11025, 3600, 0, None, "beat"),
    "loop_servers": ("loops30/machine_11", 22050, 9000, 0, None, True),
    # A real evacuation siren down a corridor. One rising whoop, repeated by the
    # mixer while the alarm lasts. The low-pass keeps it from being shrill.
    "alarm": ("freesound/hallway_siren", 22050, 3200, 5.53, 2.9, False),
    "thunder_0": ("storm/rain-thunder", 11025, 1400, 21.3, 13, False),
    "thunder_1": ("sfx100v2/sfx100v2_thunder_01", 11025, 3000, .6, 4.4, False),
    "pa_0": ("voices/pa_0", 22050, 7000, 0, None, False),
    "pa_1": ("voices/pa_1", 22050, 7000, 0, None, False),
    "pa_2": ("voices/pa_2", 22050, 7000, 0, None, False),
    "pa_3": ("voices/pa_3", 22050, 7000, 0, None, False),
}

# --- Calculated sounds -----------------------------------------------------


def thump():
    """A soft low knock: a sine that falls in pitch as it dies away.

    Phase is accumulated sample by sample. Computing sin(pitch * t) directly
    would jump whenever the pitch changes.
    """
    phase, out = 0., []
    count = int(.16 * RATE)
    for i in range(count):
        t = i / count
        phase += (52 + 60 * math.exp(-t * 9)) / RATE
        out.append(math.sin(math.tau * phase) * (math.exp(-t * 5) * min(1, t * 60)))
    return out


# Only weight under footsteps is calculated. Everything else is a recording.
SYNTHS = {"thump": thump}

# --- Signal helpers --------------------------------------------------------


def find(source):
    """Locate the recording behind a source name, whatever its file type."""
    pack, name = source.split("/")
    folder = ROOT / "source" / (pack if pack in ("kenney", "voices") else f"sounds/{pack}")
    for suffix in (".ogg", ".flac", ".wav"):
        if (folder / (name + suffix)).is_file():
            return folder / (name + suffix)
    raise FileNotFoundError(source)


def ffmpeg(arguments, samples=None):
    """Run FFmpeg on a file or on raw samples and return mono floats."""
    data = None if samples is None else array("f", samples).tobytes()
    raw = subprocess.run(["ffmpeg", "-v", "error", *arguments, "-ac", "1", "-f", "f32le", "-"],
                         input=data, stdout=subprocess.PIPE, check=True).stdout
    out = array("f", raw)
    if sys.byteorder != "little":
        out.byteswap()
    return out


@cache
def decode(source, rate, low=None, high=None):
    """Load a source at the given rate, optionally filtered."""
    chain = ([f"highpass=f={high}"] if high else []) + ([f"lowpass=f={low}"] if low else [])
    tail = (["-af", ",".join(chain)] if chain else []) + ["-ar", str(rate)]
    if source.startswith("synth/"):
        shape = SYNTHS[source[6:]]()
        return ffmpeg(["-f", "f32le", "-ar", str(RATE), "-i", "-", *tail], shape)
    return ffmpeg(["-i", str(find(source)), *tail])


def onset(data, rate):
    """Index of the first audible sample, less 2 ms so the attack survives.

    Recordings start with a little silence. Left in, it would be felt as input
    lag on every footstep and sword swing.
    """
    threshold = .06 * max(map(abs, data))
    first = next(i for i, x in enumerate(data) if abs(x) > threshold)
    return max(0, first - rate // 500)


def combine(layers):
    """Trim, retune, delay and add the layers of one sound."""
    out = []
    for layer in layers:
        data = decode(layer["source"], RATE, layer["low"], layer["high"])
        start = onset(data, RATE) if layer["start"] is None else round(layer["start"] * RATE / 1000)
        stop = len(data) if layer["length"] is None else start + round(layer["length"] * RATE / 1000)
        data = data[start:stop]
        if layer["reverse"]:
            data = data[::-1]
        offset = round(RATE * layer["delay"] / 1000)
        speed = layer["speed"]
        last = speed if layer["end"] is None else layer["end"]
        # A steady change of speed covers the same ground as its average would.
        size = int((len(data) - 1) / ((speed + last) / 2))
        bend = (last - speed) / 2 / size
        gain = layer["level"] / max(map(abs, data))
        head = max(64, layer["rise"] * RATE / 1000)
        tail = layer["fade"] * RATE / 1000
        out.extend([0.] * max(0, offset + size - len(out)))
        for i in range(size):
            # Read between samples by linear interpolation to change speed.
            position = i * speed + bend * i * i
            k = min(int(position), len(data) - 2)
            sample = data[k] + (position - k) * (data[k + 1] - data[k])
            # Start and end at zero. A clip that begins mid-wave clicks.
            out[offset + i] += sample * gain * min(1., i / head, (size - 1 - i) / tail)
    return out


def loudest(samples, rate, seconds=.05):
    """RMS level of the loudest 50 ms: close to how loud a short sound seems."""
    window = int(rate * seconds)
    energy = best = 0.
    for i, x in enumerate(samples):
        energy += x * x
        if i >= window:
            energy -= samples[i - window] ** 2
        best = max(best, energy)
    return math.sqrt(best / window)


def perceived(samples, rate):
    """Loudness of the loudest 0.4 s as a listener hears it, in LUFS.

    This is the standard broadcast measure (ITU-R BS.1770). The ear hears highs
    more easily than lows, so the filters lift one and cut the other first.
    """
    heard = ffmpeg(["-f", "f32le", "-ar", str(rate), "-i", "-",
                    "-af", "highshelf=f=1500:g=4:t=q:w=.7,highpass=f=38:t=q:w=.5", "-ar", str(rate)], samples)
    return 20 * math.log10(loudest(heard, rate, .4)) - .7


def quantize(samples, rate, target=None):
    """Even out loudness and convert to 16 bits.

    Peaks say little about loudness: a click and a rumble can share a peak and
    sound nothing alike. Clips are matched on loudness instead, so the gains in
    the Rust cue table compare directly. With a target from BALANCE the clip is
    brought to that perceived loudness. tanh bends the rare peak that would
    overflow back into range smoothly instead of chopping it flat.
    """
    # Cut the inaudible end of the tail. It would only occupy a mixer voice.
    floor = .002 * max(map(abs, samples))
    while abs(samples[-1]) < floor:
        samples.pop()
    gain = .22 / loudest(samples, rate)
    if target is not None:
        # Bending the peaks costs a little loudness, so home in on the target.
        for _ in range(4):
            level = perceived([30000 / 32768 * math.tanh(x * gain) for x in samples], rate)
            gain *= 10 ** ((target - level) / 20)
    return array("h", (round(30000 * math.tanh(x * gain)) for x in samples))


def family(name):
    """A clip's name without its variant number: glitch_2 belongs to glitch."""
    return name.rstrip("0123456789").rstrip("_")


def radio(source):
    """Treat clean speech as a helmet radio heard outside the helmet."""
    chain = ("highpass=f=300,highpass=f=300,lowpass=f=3900,"
             "acompressor=threshold=0.06:ratio=6:attack=4:release=70:makeup=4,"
             "asoftclip=type=tanh:threshold=0.55,lowpass=f=4200")
    voice = ffmpeg(["-i", str(find(source)), "-af", chain, "-ar", str(RADIO_RATE)])
    voice = voice[onset(voice, RADIO_RATE):]
    # Drop trailing silence, then frame the line with the short bursts of
    # static a radio makes as the channel opens and closes.
    level = max(map(abs, voice))
    while abs(voice[-1]) < .04 * level:
        voice.pop()
    static = random.Random(source)
    head, tail = int(.05 * RADIO_RATE), int(.11 * RADIO_RATE)
    out = []
    for i in range(head + len(voice) + tail):
        inside = head <= i < head + len(voice)
        hiss = .012 if inside else .16 * min(1., i / 20, (head + len(voice) + tail - i) / 300)
        out.append(static.uniform(-1, 1) * hiss * level + (voice[i - head] if inside else 0.))
    return ffmpeg(["-f", "f32le", "-ar", str(RADIO_RATE), "-i", "-", "-af", "lowpass=f=3800",
                   "-ar", str(RADIO_RATE)], out)


def bed(source, rate, low, start, length, loops):
    """Prepare a long recording, hiding the seam if it repeats."""
    data = [x for part in source.split("+") for x in decode(part, rate, low)]
    data = data[int(start * rate):int((start + length) * rate) if length else None]
    if not loops:
        fade = rate // 4
        return [x * min(1., i / 60, (len(data) - 1 - i) / fade) for i, x in enumerate(data)]
    # Blend the last 0.2 s into the first 0.2 s and drop it. The gains follow a
    # quarter circle so that two unrelated noises keep a constant loudness.
    # Music has to come round on the beat, so there the seam is a hundredth.
    blend = rate // (100 if loops == "beat" else 5)
    body = list(data[:-blend])
    for i in range(blend):
        angle = math.pi / 2 * i / blend
        body[i] = data[i] * math.sin(angle) + data[len(data) - blend + i] * math.cos(angle)
    return body


def write_bank(clips, path):
    """Write the header table followed by all samples. Format in the docstring."""
    table, position = [], 0
    for name, (rate, samples) in clips.items():
        label = name.encode()
        assert len(label) <= 24, name
        table.append(struct.pack("<24s3I", label, rate, position, len(samples)))
        position += len(samples)
    body = array("h")
    for _, samples in clips.values():
        body.extend(samples)
    if sys.byteorder != "little":
        body.byteswap()
    path.write_bytes(b"NSB1" + struct.pack("<I", len(clips)) + b"".join(table) + body.tobytes())
    print(f"{len(clips)} clips, {path.stat().st_size / 1e6:.2f} MB")


if __name__ == "__main__":
    fetch(check_only=True)
    clips = {}
    for name, layers in CUES.items():
        clips[name] = RATE, quantize(combine(layers), RATE, BALANCE.get(family(name)))
    for name, source in RADIO.items():
        clips[name] = RADIO_RATE, quantize(radio(source), RADIO_RATE)
    for name, (source, rate, low, start, length, loops) in BEDS.items():
        clips[name] = rate, quantize(bed(source, rate, low, start, length, loops), rate, BALANCE.get(name))
    destination = ROOT / "sfx"
    destination.mkdir(exist_ok=True)
    write_bank(clips, destination / "bank.bin")
