"""Bake every sound the game embeds into one file, assets/sfx/bank.bin.

Run with FFmpeg on PATH:

    python3 -B tools/fetch_assets.py --check
    python3 -B tools/pack_sounds.py

`--new` behind it only makes sounds that the bank does not have yet, in seconds instead of minutes,
and leaves all others in it byte for byte as they are. After changing an old one leave it out.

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

from fetch_assets import ROOT, fetch, source_path

# Working rate for one-shot effects, and the rate they are stored at.
RATE = 44100


def L(source, level, speed=1.0, delay=0, low=None, high=None, start=None, length=None, fade=23,
      rise=0, end=None, reverse=False, stutter=None, ring=None, crush=None):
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
    stutter (milliseconds, times): stick like a scratched disc. Every piece of
            that length is played so many times before the next one follows
    ring    multiply with a hum of this many Hz, which makes voices metallic
    crush   (steps, hold): rough digital sound. Only so many levels of loudness
            are left on either side of zero, and each sample is held so long
    """
    return dict(source=source, level=level, speed=speed, delay=delay, low=low, high=high,
                start=start, length=length, fade=fade, rise=rise, end=end, reverse=reverse,
                stutter=stutter, ring=ring, crush=crush)


def CUT(at, length):
    """Tear a hole of silence into the layers listed before it (milliseconds)."""
    return dict(source=None, delay=at, length=length)


# --- Effects ---------------------------------------------------------------

CUES = {
    # The Protector's jump. Air is sucked in, then slaps shut where he was: a dull
    # snap, a push of wind, and last a few sparks and specks of glass.
    "blink_0": [
        L("freesound/bamboo_swing_3", .5, 1.3, start=88, length=110, low=5000, rise=20, fade=4, reverse=True),
        L("freesound/balloon_4", 1, .62, 62, start=38, length=45, low=2600, fade=30),
        L("freesound/deep_thumps", .5, 1.5, 58, start=262, length=420, low=420, fade=300),
        L("freesound/decompression", .35, .8, 66, start=98, length=330, low=4500, fade=240),
        L("freesound/wing_flap", .5, .75, 80, start=70, length=330, low=3000, rise=20, fade=220),
        L("freesound/air_burst", .75, .8, 68, start=52, length=300, high=600, low=8000, fade=230),
        L("freesound/welding_sparks", .2, 1, 110, start=120, length=360, high=3500, fade=260),
        L("break75/bfh1_glass_falling_03", .07, 1.1, 210, high=4000, length=330, fade=240),
    ],
    "blink_1": [
        L("freesound/bamboo_swing_1", .5, 1.25, start=88, length=110, low=5000, rise=20, fade=4, reverse=True),
        L("freesound/balloon_1", 1, .6, 62, length=45, low=2600, fade=30),
        L("freesound/deep_thumps", .5, 1.4, 58, start=3127, length=420, low=420, fade=300),
        L("freesound/decompression", .35, .72, 66, start=98, length=330, low=4500, fade=240),
        L("freesound/bamboo_swing_3", .5, .6, 80, start=40, length=250, low=3000, rise=20, fade=160),
        L("freesound/air_burst", .75, .74, 68, start=52, length=300, high=600, low=8000, fade=230),
        L("freesound/welding_sparks", .2, 1, 100, start=945, length=360, high=3500, fade=260),
        L("break75/bfh1_glass_falling_04", .07, 1.1, 200, high=4000, length=330, fade=240),
    ],
    "blink_2": [
        L("freesound/bamboo_swing_2", .5, 1.3, start=95, length=110, low=5000, rise=20, fade=4, reverse=True),
        L("freesound/balloon_4", 1, .55, 62, start=38, length=45, low=2600, fade=30),
        L("freesound/deep_thumps", .5, 1.5, 58, start=6037, length=420, low=420, fade=300),
        L("freesound/decompression", .35, .88, 66, start=98, length=330, low=4500, fade=240),
        L("freesound/wing_flap", .5, .65, 80, start=70, length=330, low=2800, rise=20, fade=220),
        L("freesound/air_burst", .75, .86, 68, start=52, length=300, high=600, low=8000, fade=230),
        L("freesound/welding_sparks", .2, 1, 120, start=1570, length=360, high=3500, fade=260),
        L("break75/bfh1_glass_falling_01", .07, 1.1, 230, high=4000, length=330, fade=240),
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

# The launcher: a spring slams a steel piston home. One dry slap, hardly any ring,
# then the rest of the pressure hisses out for a moment and the drum moves on.
for i, (slap, speed, hiss) in enumerate([(2180, .74, 120), (4172, .7, 700), (2180, .8, 1300), (4172, .76, 1900)]):
    CUES[f"vector_{i}"] = [
        L("freesound/staple_gun", 1, speed, start=slap, length=70, low=7500, fade=45),
        L("freesound/nail_gun", .75, .8 + .04 * i, start=0, length=75, low=2200, fade=55),
        L("freesound/deep_thumps", .3, 2.4, start=262, length=110, low=260, fade=80),
        L("freesound/air_hiss", .24, 1, 14, start=hiss, length=170, high=1400, low=9500, rise=5, fade=150),
        L("freesound/bullet_load", .3, .95, 92 + 6 * i, start=125, fade=60),
    ]

# The blade. A thin twig whipped past a microphone is the edge: a tenth of a second,
# loudest in the middle, and once more its hiss alone, because a thin edge is heard up
# there. A sword swung slowly gives it weight, a long stick pushes the air, and a sleeve
# comes along behind. No ringing steel: a real blade in the air doesn't ring, and that is
# what makes one sound like a toy.
EDGES = [("twig_swish", 3818, 1), ("whip_swish", 1028, .95), ("twig_swish", 1738, .9), ("whip_swish", 2604, 1.04),
         ("twig_swish", 2606, .86)]
WEIGHTS = [1110, 2505, 3490, 4225, 1110]
SLEEVES = [("fabric_flap", 130), ("jacket_on", 5270), ("fabric_flap", 240), ("jacket_on", 7380), ("jacket_on", 330)]
for i, ((edge, start, speed), (sleeve, tug)) in enumerate(zip(EDGES, SLEEVES)):
    CUES[f"razor_{i}"] = [
        L(f"freesound/{edge}", 1, speed, start=start, length=150, high=650, low=11000, rise=4, fade=100),
        L(f"freesound/{edge}", .5, speed, start=start, length=130, high=3200, low=14000, rise=4, fade=90),
        L("freesound/sword_swipes", .42, .76 + .03 * (i % 3), start=WEIGHTS[i], length=170, high=130, low=2000, rise=4, fade=130),
        L("freesound/stick_swing", .26, .8, start=95, length=190, high=90, low=420, rise=10, fade=130),
        L(f"freesound/{sleeve}", .2, 1.08, 45, start=tug, length=260, high=300, low=6000, rise=40, fade=170),
    ]

# The blade arrives just after the swing, so these start 52 ms late. Flesh: cloth
# parts, something soft gives way, and nothing rings.
for i, (stab, punch, wet) in enumerate([(278, 1, .85), (703, 2, .75), (953, 1, .8), (1263, 2, .7)]):
    CUES[f"contact_{i}"] = [
        L("freesound/melon_stabs", 1, .9 - .02 * (i % 3), 52, start=stab, length=170, low=5000, fade=80, high=120),
        L(f"freesound/fist_kick_{punch}", .25, .9, 52, start=78 if punch == 1 else 28, length=200, low=700, fade=120),
        L("freesound/splat", .45, wet, 60, start=5, length=220, low=2500, fade=140),
        L("freesound/quick_rip", .16, .9, 48, start=330 + 60 * i, length=80, high=900, low=6000, rise=3, fade=55),
    ]
# Armour: the edge bites into plate, skids off, and the blow stays in the arm.
for i, (clash, first, skid) in enumerate([(12, 10, 405), (22, 10, 380), (38, 10, 420), (46, 10, 395)]):
    CUES[f"clang_{i}"] = [
        L(f"freesound/sword_clash_{clash}", .8, .78 + .04 * (i % 3), 50, length=300, high=250, low=6000, fade=250),
        L("freesound/knives_hit", .45, .8 + .05 * i, 50, start=first, length=260, high=700, low=8500, fade=230),
        L("freesound/knife_scrape", .28, .95 + .04 * i, 62, start=skid, length=170, high=1500, low=9000, rise=8, fade=130),
        L("freesound/glove_punch", .7, .8, 50, length=90, high=110, low=900, fade=60),
    ]
# An arm around somebody's neck: a glove, a sleeve, and the breath that stops.
for i, (cloth, sleeve, breath) in enumerate([("jacket_on", 310, .9), ("leather_jacket", 1160, .82), ("jacket_on", 7330, .96)]):
    CUES[f"seize_{i}"] = [
        L("freesound/glove_punch", .5, .85, length=100, high=90, low=1500, fade=60),
        L(f"freesound/{cloth}", 1, .92 + .04 * i, start=sleeve, length=360, low=5000, rise=6, fade=260),
        L("freesound/gasp_male", .4, breath, 90, start=125, length=300, high=250, low=3200, rise=15, fade=200),
    ]

# Pulling oneself up: a palm on the edge, sleeves over concrete, a boot that finds
# hold, and a short breath through the teeth.
HAULS = [("jacket_on", 4250, 3530, 2350), ("jacket_on", 1420, 2600, 4440), ("leather_jacket", 1160, 5900, 2350),
         ("jacket_on", 5240, 1000, 4440)]
for i, (cloth, sleeve, breath, palm) in enumerate(HAULS):
    CUES[f"haul_{i}"] = [
        L("freesound/hand_slides", .8, .85 + .04 * (i % 3), start=325, length=90, low=3200, fade=65),
        L("freesound/hand_slides", .4, .75, 90, start=palm, length=230, low=4500, rise=30, fade=130),
        L(f"freesound/{cloth}", 1, .9 + .04 * (i % 2), 50, start=sleeve, length=400, low=4800, rise=40, fade=220),
        L("freesound/panting", .34, .92 + .03 * i, 110, start=breath, length=330, high=350, low=5200, rise=40, fade=200),
        L("fantozzi/Fantozzi-SandL1" if i % 2 else "fantozzi/Fantozzi-SandR1", .5, .78, 240 + 20 * i, low=2400, fade=120),
    ]
# Throwing a body off the shoulder. The game plays it at the moment it leaves: the breath
# goes out with it, a coat is torn off a shoulder, and then only the air behind something
# heavy.
for i, (cloth, sleeve, grunt, speed) in enumerate([("jacket_on", 1420, 4200, .92), ("leather_jacket", 3820, 9750, .86),
                                                   ("jacket_on", 4150, 4200, 1)]):
    CUES[f"heave_{i}"] = [
        L("freesound/panting", .6, speed, start=62, length=260, high=250, low=4200, rise=5, fade=200),
        L("freesound/grunts", .4, speed, 5, start=grunt, length=310, high=90, low=1000, rise=12, fade=170),
        L(f"freesound/{cloth}", 1, .84 + .04 * i, start=sleeve, length=420, high=120, low=4500, rise=12, fade=330),
        L("freesound/fabric_flap", .95, .8 + .05 * i, 6, start=125, length=300, high=110, low=4000, rise=6, fade=200),
        L("freesound/bag_movement", .5, .72, 40, start=150, length=330, low=3200, rise=20, fade=200),
        L("freesound/sword_swipes", .3, .5, 170, start=2505, length=200, low=700, rise=40, fade=130),
    ]
# A body thrown against something, or fallen from high up: one dead weight on concrete,
# no bounce and no ring. Arms, legs and buckles follow a moment later.
for i, (first, at, speed, coat) in enumerate([("ground_thump", 529, .95, 330), ("body_thump", 366, .8, 7380), ("ground_thump", 529, .84, 1440)]):
    CUES[f"slam_{i}"] = [
        L(f"freesound/{first}", 1, speed, start=at, length=230, low=5500, fade=170),
        L(f"freesound/fist_kick_{1 + i % 2}", .6, .72, 3, start=28 if i % 2 else 76, length=230, low=900, fade=170),
        L("freesound/glove_punch", .6, .85 + .06 * i, length=100, high=1100, low=6500, fade=70),
        L("freesound/melon_stabs", .3, .75, 6, start=278 + 425 * (i % 2), length=130, low=2400, high=150, fade=90),
        L("freesound/body_fall_4", .6, .9 - .04 * i, 95 + 25 * i, start=482, length=320, low=2200, fade=180),
        L("freesound/jacket_on", .4, .95, 15, start=coat, length=330, high=250, low=4500, rise=6, fade=260),
        L("freesound/climbing_gear", .09, .9, 120, start=3950, length=500, high=900, fade=300),
    ]
# A detent on the launcher: a click no longer than a fingernail is wide, and a second
# one as the spring settles.
for i, (tick, speed) in enumerate([(829, 1.15), (2081, 1.05), (829, 1.3), (2081, 1.22)]):
    CUES[f"flick_{i}"] = [
        L("freesound/flashlight_clicks", 1, speed, start=tick, length=45, high=500, low=10000, fade=36),
        L("freesound/shutter", .3, 1.25, 30 + 5 * i, start=96, length=30, high=900, low=9000, fade=22),
        L("freesound/flat_button", .3, 1.3, start=2325, length=45, high=150, low=3000, fade=30),
    ]

# The ARC. The strike is a real one: a welding rod touching steel. When it breaks off,
# the last of it runs away across the metal and a relay lets go.
for i, (strike, after) in enumerate([(1566, 3070), (1656, 3980), (1058, 3280)]):
    CUES[f"arc_on_{i}"] = [
        L("freesound/welding_sparks", 1, .95, start=strike, length=80, low=9500, fade=60),
        L("freesound/drill_switch", .5, .72, start=66, length=110, low=5000, fade=80),
        L("freesound/deep_thumps", .3, 2.1, 2, start=262, length=170, low=280, fade=130),
        L("freesound/welding_sparks", .4, 1, 40, start=after, length=280, low=8500, rise=20, fade=220),
        L("freesound/flash_crackle", .3, 1.15, 20, start=33, length=260, high=900, fade=120),
    ]
    CUES[f"arc_off_{i}"] = [
        L("freesound/welding_sparks", .6, 1.05, start=after, length=200, low=8000, fade=170, end=.55),
        L("freesound/flash_crackle", .7, .95 + .06 * i, 50, start=33, length=290, high=700, low=8000, fade=180),
        L("freesound/bike_click", .5, .85, 95 + 12 * i, start=62, length=70, low=4500, fade=45),
    ]

# One discharge of an old transformer, slowed down until it has some body. arcing.rs
# plays it at every half wave of the current.
CUES |= {f"arc_pop_{i}": [L("freesound/sizzling_transformer", 1, .4, start=start, length=3.2, low=9000, fade=5)]
         for i, start in enumerate((2475.3, 3234.9))}

# Loudness each replaced sound had when the game was last balanced by ear, in
# LUFS (see perceived()). New recordings are brought to the same level, so the
# gains in src/audio/cues.rs stay right. Clips not listed keep the older rule.
BALANCE = {
    "glitch": -18.5, "rift": -16., "blink": -13.3, "well_push": -16.5, "well_pull": -16.5, "tackle": -18.5, "plunge": -19.5, "draw": -21.,
    "dive": -20., "slice": -14.5, "rend": -18.5, "spatter": -24., "lens": -25.,
    "boost": -17., "rung": -21., "step_duct": -17.5, "step_duct_soft": -19.5, "groan": -22.,
    "muffle": -22., "slit": -19.5, "wrench": -23., "kick": -19.5, "knees": -21.5, "gear": -23., "canopy": -24.,
    "vector": -17., "razor": -16.5, "contact": -18.6, "clang": -16.5, "seize": -22.,
    "haul": -21., "heave": -20., "slam": -17.5, "flick": -27., "arc_on": -16., "arc_off": -19., "arc_pop": -28., "loop_arc": -16., "loop_rush": -16.,
    "loop_flap": -20., "siren_far": -18., "far_train": -20., "far_horn": -20., "far_dog": -21., "far_jet": -20., "guard": -14.8, "lure": -19.7,
    "switch": -24.5, "power": -15.5, "thud": -22.7, "slide": -19.4, "mantle": -20.2, "parry": -15.6,
    "hurt": -21.1, "pickup": -18.4, "objective": -15., "denied": -22.5, "overclock_on": -15.9,
    "overclock_off": -16.2, "blackout_on": -18.6, "blackout_off": -19.4, "body": -21.2,
    "honk": -14., "chirp": -17., "douse": -20., "kindle": -23., "ignite": -17., "powder": -15.5, "puff": -21., "loop_mains": -13., "loop_tubes": -15., "loop_sizzle": -16., "loop_fire": -27., "loop_bell": -18., "loop_shower": -24., "loop_tape": -24., "door_open": -15.8, "door_shut": -17.6, "lift_go": -17.4, "lift_stop": -17.2, "breaker_on": -16.2,
    "cast": -17., "bite_metal": -17., "bite_stone": -17., "bite_wood": -17.5, "bite_soft": -19.5, "taut": -18.5, "unhook": -22., "latch": -23., "clatter": -19., "scrape": -23., "chip": -20., "chip_long": -20.,
    "optic_on": -25., "optic_off": -26., "optic_step": -28., "loop_winch": -18., "loop_spool": -20., "breaker_off": -17.9, "alarm": -14.3, "blast": -20.6, "spark": -15.7,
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

# --- Glass -------------------------------------------------------------------
# Three kinds of it (src/glazing.rs), and each one goes in its own way. The game plays the
# break when the pane is hit. What reaches the floor later has recordings of its own,
# because only the rules know when that is (src/shards.rs).

# Toughened: the tension of the whole pane lets go in one dry crack, brighter than anything
# else in the game. Then it creaks and ticks while the crumbs lose hold of each other.
for i, (snap, smash, shatter, ticks) in enumerate([
    (("ice_crack_3", 1485), 1194, ("glass_shatter_1", 5), 860), (("ice_crack_1", 130), 7850, ("glass_shatter_4", 5), 1115),
    (("ice_crack_3", 1910), 10938, ("glass_shatter_2", 460), 500), (("ice_crack_3", 1330), 13545, ("glass_shatter_1", 5), 1000),
]):
    speed = 1 + .04 * (i % 3)
    CUES[f"tough_{i}"] = [
        L(f"freesound/{snap[0]}", 1, .92 * speed, start=snap[1], length=60, high=350, fade=45),
        L("freesound/glass_smashes", .75, 1.08 * speed, start=smash, length=300, high=260, fade=230),
        L(f"freesound/{shatter[0]}", .6, 1.02 * speed, 3, start=shatter[1], length=330, high=900, fade=240),
        L("freesound/deep_thumps", .28, 2.1, start=262, length=130, low=320, fade=100),
        L("freesound/ice_crack_2", .8, 1.35 * speed, 45, start=ticks, length=430, high=1600, rise=8, fade=260),
        L("break75/bfh1_glass_falling_02", .16, 1.2, 190, start=200, high=2500, rise=20, fade=200),
    ]
# Thousands of crumbs on a hard floor. Glass falling, again and again, each time a little
# different, dense at first and then thinning out until single ones can be heard.
FALLS = ["break75/bfh1_glass_falling_04", "break75/bfh1_glass_falling_02", "break75/bfh1_glass_falling_01", "break75/bfh1_glass_falling_03"]
for i in range(4):
    rain = random.Random(41 + i)
    layers, at = [], 0
    for k in range(13):
        # The first ones are only the first ones.
        level = (1 - k / 13) ** 1.5 * rain.uniform(.7, 1) * (.42, .68, .88, 1)[min(k, 3)]
        layers.append(L(FALLS[(i + k * 3 + k // 4) % 4], level, rain.uniform(.95, 1.45), at, high=1300, rise=0 if k == 0 else 12, fade=140))
        at += rain.uniform(38, 60) * (1 + .22 * k)
    CUES[f"hail_{i}"] = layers + [
        L("break75/bfh1_falling_04", .22, 1.5 + .1 * i, 20, start=80, length=900, high=2600, rise=60, fade=600),
        L("freesound/chandelier_swing", .10, 1.25 + .07 * i, 240, start=245 + 330 * (i % 3), length=1300, high=3000, rise=120, fade=800),
    ]
# Plain: a crash, and the long blades ring against each other while they lose their hold.
for i, (smash, shatter, ring) in enumerate([(1194, ("glass_shatter_1", 5), 245), (7850, ("glass_shatter_2", 400), 570),
                                            (10938, ("glass_shatter_4", 5), 900), (13545, ("printer_smash", 0), 435)]):
    CUES[f"pane_{i}"] = [
        L("freesound/glass_smashes", 1, .88 + .03 * (i % 3), start=smash, length=760, high=180, fade=420),
        L(f"freesound/{shatter[0]}", .55, .92, 22, start=shatter[1], length=620, high=300, fade=300),
        L("freesound/chandelier_swing", .16, .82 + .06 * i, 170, start=ring, length=1500, high=1400, rise=60, fade=1000),
        L(FALLS[i], .22, .85, 230, high=1500, fade=150),
    ]
# One blade that bursts on the floor, and what is left of it skipping away.
for i, (start, speed, length) in enumerate([(4315, 1.05, 200), (16520, 1.2, 240), (1765, 1.1, 190), (4630, 1.15, 180), (13980, .95, 260), (11365, 1.05, 200)]):
    CUES[f"shard_{i}"] = [
        L("freesound/glass_smashes", 1, speed, start=start, length=length, high=500, fade=130),
        L(FALLS[(i + 1) % 4], .4, 1.1 + .05 * i, 40 + 8 * i, high=2200, length=300, fade=170),
        L("freesound/bottle_break", .22, 1.35 + .06 * i, 4, start=15, length=90, high=900, fade=60),
    ]
for i, (start, tail) in enumerate([(4315, 860), (16520, 975), (4315, 1275)]):
    CUES[f"shard_big_{i}"] = [
        L("freesound/glass_smashes", 1, .82 + .06 * i, start=start, length=330, high=260, fade=220),
        L("freesound/glass_shatter_4", .45, .9 + .07 * i, 12, start=5 if i % 2 else 185, length=280, high=900, fade=180),
        L("freesound/bottle_smash", .4, .95 + .08 * i, 70, start=tail, length=420, high=1500, rise=6, fade=280),
        L(FALLS[i], .3, 1.05, 160, high=2000, fade=150),
    ]
# Wired: no crash. A dull crunch, because the mesh holds on to everything, and then the
# wire itself: links that jump, and one that is pulled out.
for i, (smash, grind, rattle) in enumerate([(10938, 1285, 105), (7850, 975, 245), (13545, 1440, 105)]):
    CUES[f"wired_{i}"] = [
        L("freesound/glass_smashes", 1, .74 + .03 * i, start=smash, length=300, high=120, low=3400, fade=220),
        L("freesound/plank_chain_smash", .8, .92 + .05 * i, 4, start=212, length=520, high=150, low=6500, fade=380),
        L("freesound/ice_crack_3", .55, .8, 20, start=grind, length=520, high=500, low=6000, fade=200),
        L("freesound/lock_rattle", .35, .82 + .05 * i, 130, start=rattle, length=330, high=900, rise=5, fade=160),
        L("freesound/steel_chain_drop", .30, .95, 95 + 30 * i, start=30, length=300, high=1200, fade=200),
        L(FALLS[i], .16, 1.05, 170, high=2500, fade=140),
    ]
# The torn mesh, shaken once more: wire that rattles, a few bits that let go of it, and the
# squeal of steel that is bent back and forth.
for i, (gear, creak) in enumerate([(4490, 700), (5230, 1700), (6265, 2900), (3960, 3800)]):
    CUES[f"mesh_{i}"] = [
        L("freesound/lock_rattle", 1, .9 + .07 * i, start=105 if i % 2 else 245, length=500 if i % 2 else 380, high=500, fade=300),
        L("freesound/climbing_gear", .7, .9 + .06 * i, 30, start=gear, length=430, high=900, fade=330),
        L("freesound/metal_creak", .55, 1.5 + .15 * i, 20, start=creak, length=640, high=400, rise=50, fade=420),
        L(FALLS[(i + 2) % 4], .22, 1.2, 80, high=2500, length=260, fade=150),
    ]
# Crumbs under a sole. They do not ring, they grind: many tiny cracks at once.
for i, (grind, second, grit) in enumerate([(850, 1285, "L1"), (1330, 850, "R1"), (500, 1440, "L2"), (1100, 975, "R2"), (930, 1725, "L1")]):
    CUES[f"crunch_{i}"] = [
        L("freesound/ice_crack_2", 1, .85 + .05 * (i % 3), start=grind, length=230, high=700, low=11000, fade=130),
        L("freesound/ice_crack_3", .45, 1.15 + .06 * i, 12, start=second, length=210, high=900, low=9000, fade=120),
        L(f"fantozzi/Fantozzi-Sand{grit}", .5, 1.15, high=1200, length=240, fade=110),
        L(FALLS[i % 4], .28, 1.35 + .05 * i, 25, high=3000, length=200, fade=130),
    ]
BALANCE |= {"tough": -15.3, "hail": -18., "pane": -16.5, "shard": -20., "shard_big": -17.5, "wired": -17., "mesh": -21.5, "crunch": -21.}

# --- The third round of moves ----------------------------------------------

# Glitch, leaving. The picture falls apart, and so does the sound: scraps of a
# modem, a voice and a gasp played backwards, one after the other, stuck, and
# stored with far too few bits, over a sub that drops away. After 148 ms
# everything stops dead. The mixer keeps the room silent as well until the Rift
# opens. The scraps are short, and no two of them share a register: a wall of noise
# would tear as well, but nobody wants to hear that a hundred times.
def tear(data, piece, voice, words, breath, drop, slots):
    """One Glitch. Each argument is (start in ms, speed), slots says when the voice
    and the breath begin (ms)."""
    second, third = slots
    return [
        L("freesound/balloon_1", .4, .7, length=30, low=1800, fade=22),
        L("freesound/modem", .3, data[1], start=data[0], length=piece, stutter=(piece, 40 // piece + 1), crush=(6, 4),
          high=500, low=4200, fade=10),
        L(voice, .7, words[1], second, start=words[0], length=40, high=250, low=4500, reverse=True, stutter=(20, 2),
          crush=(9, 5), rise=4, fade=8),
        L("freesound/breathing", .55, breath[1], third, start=breath[0], length=90, high=700, low=5000, reverse=True,
          ring=90, crush=(12, 5), rise=36, fade=3),
        L("freesound/deep_thumps", 1, 2.4, start=drop, length=230, low=220, fade=60, end=.5),
        CUT(second - 9, 7),
        CUT(148, 200),
    ]


WHISPER, RADIO_MAN, GASP = "freesound/whispers", "freesound/radio_man", "freesound/gasp"
CUES |= {
    "glitch_0": tear((5150, 1.2), 11, WHISPER, (3480, .9), (3315, 1.1), 262, (52, 88)),
    "glitch_1": tear((4300, .8), 17, RADIO_MAN, (60, .8), (1125, 1.2), 3127, (40, 92)),
    "glitch_2": tear((7080, 1), 8, GASP, (560, .7), (4210, 1), 6037, (60, 96)),
    "glitch_3": tear((5700, .7), 13, WHISPER, (6810, .7), (1720, .9), 262, (46, 84)),
    "glitch_4": tear((7600, 1.5), 10, RADIO_MAN, (400, 1.1), (1520, 1.3), 3127, (56, 100)),
    "glitch_5": tear((4600, 1.1), 19, GASP, (600, 1.2), (3315, .8), 6037, (44, 90)),
}


# Glitch, arriving. The world is back at once: air slaps shut around the player,
# ice cracks through it, a last scrap of data runs dry, and the floor answers.
def snap_back(crack, thump, data, speed):
    return [
        L("freesound/balloon_4", 1, .5 * speed, start=38, length=45, low=2400, fade=30),
        L(crack[0], .55, crack[1] * speed, start=crack[2], length=140, high=500, low=9000, fade=110),
        L("freesound/deep_thumps", .8, 1.35 * speed, 2, start=thump, length=420, low=260, fade=330),
        L("freesound/decompression", .5, .8 * speed, 6, start=98, length=260, low=3500, fade=220),
        L("freesound/modem", .16, 1.1 * speed, 30, start=data, length=30, stutter=(6, 4), crush=(5, 7), high=900, fade=60),
        L("freesound/breathing", .16, .8, 70, start=4210, length=170, high=400, low=5000, rise=30, fade=130, crush=(24, 5)),
    ]


CUES |= {
    "rift_0": snap_back(("freesound/ice_crack_1", .8, 138), 262, 5150, 1),
    "rift_1": snap_back(("freesound/ice_crack_2", .7, 1443), 3127, 7080, .93),
    "rift_2": snap_back(("freesound/ice_crack_3", .75, 1558), 6037, 4300, 1.08),
    "rift_3": snap_back(("freesound/ice_crack_1", .7, 533), 3127, 7600, 1.02),
    "rift_4": snap_back(("freesound/ice_crack_3", .85, 1733), 262, 5700, .97),
}


# Impulse. Space bends: everything is drawn in for 0.08 s, as long as the picture gathers
# in front of the palm (GATHER in gravity.rs), then a very
# deep push with soft edges. A steel frame and a ship's hull take the strain, ice
# cracks, a rubbed glass slides down, and dust and grit settle. Pulling is the same
# film backwards: the strain and the glass come first and rise into the push.
def push(steel, bend, hull, thump, ice, grit):
    return [
        # The key press has to be heard at once: a dull knock of air, then the suck.
        L("freesound/balloon_1", .3, .55, length=40, low=900, fade=26),
        L("freesound/bamboo_swing_1", .9, .95, start=60, length=86, low=3500, rise=2, fade=3, reverse=True),
        L("freesound/decompression", .5, .55, start=98, length=44, low=1800, rise=2, fade=4, reverse=True),
        L("freesound/deep_thumps", 1, .8, 76, start=thump, length=800, low=170, rise=4, fade=620),
        L("freesound/balloon_4", .5, .4, 78, start=38, length=50, low=500, fade=36),
        L("freesound/blast_ied", .42, .5, 78, start=2033, length=330, low=240, rise=10, fade=290),
        L("freesound/metal_creak", .27, bend, 95, start=steel, length=480, high=130, low=2200, rise=40, fade=420, end=bend * .55),
        L("freesound/ship_groan", .22, .7, 100, start=hull, length=450, high=140, low=900, rise=40, fade=380, end=.45),
        L(ice[0], .3, .5, 88, start=ice[1], length=130, high=300, low=5000, fade=100),
        L("freesound/bowed_glass", .11, 1.25, 86, start=420, length=800, high=900, rise=20, fade=700, end=.45),
        L("break75/bfh1_rock_falling_01", .1, .9, 400, start=grit, length=650, high=500, low=5500, rise=120, fade=500),
    ]


def pull(steel, bend, hull, thump, ice, grit):
    return [
        L("freesound/balloon_1", .3, .5, length=40, low=900, fade=26),
        L("freesound/bamboo_swing_1", .35, .8, start=40, length=110, low=3000, rise=2, fade=60),
        L("freesound/bowed_glass", .11, .5, start=420, length=300, high=900, rise=60, fade=20, end=1.5),
        L("freesound/metal_creak", .27, bend * .55, start=steel, length=240, high=130, low=2200, rise=120, fade=14, end=bend * 1.3),
        L("freesound/ship_groan", .2, .5, start=hull, length=210, high=140, low=900, rise=120, fade=14, end=.9),
        L("freesound/deep_thumps", .5, 1.1, start=thump, length=320, low=110, rise=120, fade=8, reverse=True),
        L("freesound/deep_thumps", 1, .85, 300, start=thump, length=700, low=180, rise=6, fade=560),
        L("freesound/decompression", .45, .6, 300, start=98, length=200, low=1600, fade=170),
        L(ice[0], .3, .5, 302, start=ice[1], length=130, high=300, low=5000, fade=100),
        L("break75/bfh1_rock_falling_01", .1, 1, 400, start=grit, length=520, high=500, low=5500, rise=90, fade=400),
    ]


BENDS = [
    (1000, .95, 3850, 262, ("freesound/ice_crack_1", 533), 100),
    (2300, .82, 5450, 3127, ("freesound/ice_crack_2", 1443), 400),
    (3600, 1.08, 10300, 6037, ("freesound/ice_crack_3", 1558), 250),
]
for i, bend in enumerate(BENDS):
    CUES[f"well_push_{i}"] = push(*bend)
    CUES[f"well_pull_{i}"] = pull(*bend)

# From above. First the impact: a coat, both boots and the whole weight on somebody's
# shoulders. The game plays Contact at the same time, which starts 52 ms later and
# lies in the middle, so this stays below it.
for i, (boots, first) in enumerate([(1, 366), (2, 366), (1, 380)]):
    CUES[f"tackle_{i}"] = [
        L("freesound/body_thump", 1, .82 - .05 * i, 2, start=first, length=380, low=800, fade=260),
        L(f"freesound/fist_kick_{boots}", .7, .66, start=76 if boots == 1 else 28, length=240, low=600, fade=170),
        L(f"freesound/fist_kick_{3 - boots}", .4, .72, 58, start=28 if boots == 1 else 76, length=220, low=500, fade=160),
        L("kenney/cloth2", .6, .85 + .05 * i, low=4500),
        L("freesound/bag_movement", .35, .75, 70, start=150, length=320, low=3500, rise=30, fade=180),
    ]
# A sixth of a second after that the blade goes in, short and dry. The breath leaves
# with it and cloth settles. Drawing it out again is a sound of its own, because the
# game decides when (finisher.rs has the times): steel along cloth, and a glove.
for i, (stab, breath, out) in enumerate([(278, .84, 6330), (478, .92, 6380), (703, .78, 6300)]):
    CUES[f"plunge_{i}"] = [
        L("freesound/knife_stab", 1, .74, start=stab - 3, length=130, high=110, low=3200, fade=100),
        L("freesound/knife_drawn", .2, 1.25, start=out, length=120, high=900, low=6500, rise=6, fade=70),
        L("freesound/glove_punch", .4, .62, 4, length=150, low=700, fade=90),
        L("freesound/gasp_male", .5, breath, 45, start=125, length=360, high=200, low=3000, rise=20, fade=260),
        L("freesound/bag_movement", .28, .7, 230, start=150, length=330, low=2600, rise=60, fade=200),
    ]
    CUES[f"draw_{i}"] = [
        L("freesound/knife_drawn", 1, .95 - .05 * i, start=out, length=230, high=700, low=7000, rise=4, fade=150),
        L("freesound/bag_movement", .5, .8, start=150 + 60 * i, length=260, low=2200, rise=3, fade=180),
        L("freesound/glove_punch", .3, .7, 20, length=120, low=600, fade=90),
    ]

# The same from high up, with the world pulling (plunge.rs). It has four parts.
#
# First the leap: the coat is torn upwards, and the air is drawn in for the roar that
# rush.rs lets grow from there.
for i, (swing, coat, speed) in enumerate([(1, 125, .72), (3, 240, .66), (2, 125, .6)]):
    CUES[f"dive_{i}"] = [
        L("freesound/fabric_flap", .8, .92 - .06 * i, start=coat, length=200, high=90, low=5000, rise=4, fade=130),
        L(f"freesound/bamboo_swing_{swing}", 1, speed, 10, start=40, length=230, low=3200, rise=70, fade=60),
        L("freesound/stick_swing", .9, .62, 20, start=60, length=230, high=45, low=420, rise=90, fade=90),
        L(f"freesound/sword_move_{1 + i}", .3, .9, 40, start=15, length=150, high=1500, low=9000, rise=30, fade=110),
    ]
# Then the slice, all of it in the same instant: steel through a coat, something wet that
# gives way, two bodies that meet, and below them a blow one feels rather than hears. The
# steel leads by the few milliseconds the ear needs to tell it from the thud.
for i, (stab, sweep, first, boots, low) in enumerate([(477, (11, 28), 366, 1, 262), (702, (12, 158), 380, 2, 3122), (477, (12, 170), 366, 2, 262)]):
    blade, edge = sweep
    CUES[f"slice_{i}"] = [
        L("rpg80/blade_02", .75, .92 + .05 * i, start=147, length=90, high=1800, low=12000, fade=75),
        L(f"freesound/blade_{blade}", .85, .92 - .05 * i, start=edge, length=105, high=1300, low=12500, rise=1, fade=80),
        L("freesound/knife_scrape", .3, .94 - .04 * i, 6, start=480, length=330, high=2200, low=9500, fade=300),
        L("freesound/melon_stabs", 1.15, .84 - .03 * i, 3, start=stab, length=170, high=90, low=7500, fade=90),
        L("freesound/splat", .85, .78 + .05 * i, 12, start=2, length=380, high=110, low=6500, fade=290),
        L("freesound/quick_rip", .5, .8, 4, start=338, length=150, high=600, low=7000, rise=2, fade=100),
        L("freesound/body_thump", 1, .74 - .03 * i, 5, start=first, length=260, low=2600, fade=190),
        L(f"freesound/fist_kick_{boots}", .9, .6, 5, start=76 if boots == 1 else 28, length=250, low=800, fade=190),
        L("freesound/ground_thump", .7, .8, 64 + 6 * i, start=527, length=260, low=1700, fade=200),
        L("freesound/deep_thumps", 1, 1.12 - .06 * i, 6, start=low, length=620, low=210, fade=470),
        L("freesound/gasp_male", .34, .82 + .04 * i, 62, start=125, length=330, high=200, low=2800, rise=20, fade=250),
    ]
# Then the blade is torn out: it sticks for a moment, comes free with a smack, and rings.
for i, (stab, edge) in enumerate([(952, 150), (1262, 165), (702, 140)]):
    CUES[f"rend_{i}"] = [
        L("freesound/quick_rip", .7, .95 + .08 * i, start=338, length=120, high=350, low=7000, rise=2, fade=70),
        L("freesound/splat", .6, 1.1 - .06 * i, 4, start=0, length=60, high=250, low=5500, rise=30, fade=8, reverse=True),
        L("freesound/melon_stabs", .9, 1.02 + .05 * i, 52, start=stab, length=130, high=160, low=6500, fade=80),
        L("freesound/blade_12", .6, 1.05 - .05 * i, 50, start=edge, length=110, high=1700, low=12000, rise=6, fade=70),
        L("freesound/knife_drawn", .4, 1.1, 60, start=6330, length=300, high=1500, low=9000, rise=8, fade=240),
        L("freesound/bag_movement", .5, .8, 30, start=150 + 60 * i, length=280, low=2200, rise=20, fade=190),
    ]
# And last the drops come down around it, thick ones and small ones, no two the same.
for i in range(4):
    fall = random.Random(f"spatter {i}")
    CUES[f"spatter_{i}"] = [L("freesound/splat", .7, 1.35 + .1 * i, start=3, length=60, high=250, low=4200, fade=45)] + [
        L("freesound/splat", fall.uniform(.12, .5) * (1 - .45 * k / 17), fall.uniform(1.5, 3), 15 + 400 * (k / 17) ** 1.5 + fall.uniform(0, 14),
          start=fall.choice([2, 48, 96]), length=fall.uniform(22, 55), high=500, low=fall.uniform(3000, 6000), fade=14)
        for k in range(1, 18)
    ]
# Assassinations from behind. The game decides when each part is heard (assassin.rs), so
# every part is a sound of its own.
#
# A glove shuts a mouth: the slap, a sleeve, and a shout that stays behind the hand.
# Leather keeps everything above a hum to itself, and the breath has to leave through the
# nose. The recording begins with somebody breathing in, which is left out.
for i, (voice, after, speed, cloth, sleeve) in enumerate([("03", 158, .78, "jacket_on", 310), ("06", 72, .70, "leather_jacket", 1160),
                                                          ("14", 172, .74, "jacket_on", 7330)]):
    CUES[f"muffle_{i}"] = [
        L("freesound/glove_punch", .75, 1.02 - .05 * i, length=90, high=130, low=2600, fade=60),
        L(f"freesound/{cloth}", .6, 1, start=sleeve, length=330, low=4600, rise=4, fade=230),
        L(f"strain/slightscream-{voice}", .8, speed, 42, start=after, length=180, high=110, low=430, rise=14, fade=70),
        L("freesound/gasp_male", .22, 1.25, 60, start=125, length=300, high=1100, low=2900, rise=25, fade=200),
    ]
# A blade drawn across a throat. The edge itself is heard only while it parts a collar and
# skin. From then on it is wet, and the breath leaves the wrong way.
for i, (stab, rip, drain) in enumerate([(278, 330, 11050), (953, 385, 12300), (703, 440, 10400)]):
    CUES[f"slit_{i}"] = [
        L("freesound/quick_rip", .42, .78 + .05 * i, start=rip, length=110, high=700, low=5200, rise=5, fade=70),
        L("freesound/knife_drawn", .16, .82, 6, start=6330, length=170, high=1300, low=5200, rise=25, fade=100),
        L("freesound/melon_stabs", .9, .66, 8, start=stab, length=140, high=110, low=2700, fade=90),
        L("freesound/splat", .75, .82 + .05 * i, 62, start=5, length=250, low=3000, fade=170),
        L("freesound/wet_splat", .3, 1.25, 165 + 15 * i, length=240, low=4200, fade=170),
        L("freesound/hydrophone_drain", .5, 1.35, 130, start=drain, length=620, high=130, low=1500, rise=70, fade=300),
        L("freesound/gasp_male", .34, .62, 95, start=125, length=300, high=170, low=1300, rise=40, fade=220),
    ]
# The blade is turned once while it is in: something soft, a strap that creaks, and a breath
# that nothing comes of.
for i, (stab, creak) in enumerate([(478, 3820), (1263, 1160), (278, 5900)]):
    CUES[f"wrench_{i}"] = [
        L("freesound/melon_stabs", 1, .52 + .04 * i, start=stab, length=110, high=90, low=1700, rise=4, fade=80),
        L("freesound/splat", .3, .62, 24, start=5, length=150, low=1800, rise=6, fade=110),
        L("freesound/leather_jacket", .5, .74, start=creak, length=230, high=150, low=3200, rise=10, fade=160),
        L("freesound/gasp_male", .4, .72 - .05 * i, 12, start=125, length=230, high=130, low=1000, rise=15, fade=160),
    ]
# A boot into the hollow of a knee or the small of a back: sole, trousers, and the weight
# that was standing there.
for i, (first, coat) in enumerate([(1, 1420), (2, 4150), (1, 5240)]):
    CUES[f"kick_{i}"] = [
        L(f"freesound/fist_kick_{first}", 1, .78 - .05 * i, start=76 if first == 1 else 28, length=230, low=1500, fade=160),
        L("freesound/glove_punch", .65, .74 + .06 * i, length=120, low=2200, fade=80),
        L("freesound/body_thump", .4, 1.1, 4, start=366, length=240, low=460, fade=170),
        L("freesound/jacket_on", .4, 1.05, 6, start=coat, length=280, high=250, low=4500, rise=6, fade=210),
    ]
# Two knees come down on concrete, never quite together.
for i, (gap, speed) in enumerate([(52, 1.16), (38, 1.05), (70, 1.1)]):
    CUES[f"knees_{i}"] = [
        L("freesound/ground_thump", 1, speed, start=529, length=130, low=2100, fade=90),
        L("freesound/glove_punch", .35, .9, length=70, high=500, low=3800, fade=50),
        L("freesound/body_fall_4", .8, speed, gap, start=482, length=210, low=2000, fade=150),
        L("freesound/jacket_on", .3, 1, 12, start=330 + 2100 * i, length=280, high=250, low=4200, rise=8, fade=220),
    ]
# What somebody was holding lands beside them: a rifle's stock, its magazine, its sling.
for i, (rattle, speed) in enumerate([(3950, .92), (4300, .84)]):
    CUES[f"gear_{i}"] = [
        L("freesound/pipe_fist_1", .5, .8 + .1 * i, length=130, high=160, low=2300, fade=95),
        L("freesound/charger_insert", .7, .8 * speed, 4, length=150, high=250, low=5200, fade=90),
        L("freesound/ground_thump", .5, 1.3, start=529, length=90, low=1200, fade=70),
        L("freesound/charger_insert", .35, 1.05 * speed, 118 + 26 * i, length=110, high=400, low=5200, fade=70),
        L("freesound/climbing_gear", .22, speed, 40, start=rattle, length=420, high=800, low=7000, fade=280),
    ]
# An open umbrella lands on its rim: taut cloth over thin ribs, and it rocks once.
for i, speed in enumerate([.95, 1.08]):
    CUES[f"canopy_{i}"] = [
        L("freesound/wing_flap", .8, .62 * speed, start=70, length=260, high=90, low=2600, fade=190),
        L("freesound/fabric_flap", .7, .9 * speed, 5, start=125 + 115 * i, length=260, high=150, low=4200, rise=5, fade=190),
        L("freesound/metal_taps", .1, 1.35 * speed, 8, length=120, high=900, low=6000, fade=90),
        L("freesound/bag_movement", .5, .9 * speed, 230, start=150, length=280, low=2600, rise=50, fade=170),
    ]

# The second jump: a valve opens for a moment and a coil in the boots lets go.
for i, (air, coil) in enumerate([(1, .8), (.92, .72), (1.08, .86)]):
    CUES[f"boost_{i}"] = [
        L("freesound/air_burst", 1, air, start=52, length=260, high=250, low=6500, fade=200),
        L("freesound/coil_release", .55, coil, 4, start=708, length=200, high=200, low=6500, fade=150),
        L("freesound/air_hiss", .3, 1.3 * air, 20, start=0, length=280, high=900, low=8000, rise=15, fade=220),
        L("freesound/deep_thumps", .55, 2.2, start=262, length=240, low=240, fade=190),
        L("kenney/cloth2", .3, 1.1, 25, low=3500),
    ]

# A glove or a boot on a rung: a real hand on a real pipe, with some leather.
RUNGS = [("pipe_slap_1", 53, .9), ("pipe_knock", 13, .8), ("pipe_slap_2", 73, .85), ("pipe_fist_1", 63, .9),
         ("pipe_fist_2", 73, 1), ("pipe_slap_1", 53, .76), ("pipe_fist_1", 63, .76), ("pipe_slap_2", 73, 1.02)]
for i, (pipe, start, speed) in enumerate(RUNGS):
    CUES[f"rung_{i}"] = [
        L(f"freesound/{pipe}", 1, speed, start=start, length=430, high=150, low=2600, fade=400),
        L("freesound/hand_slides", .16, .9, 6, start=705 if i % 2 else 2290, length=120, low=4500, fade=80),
        L("kenney/cloth2", .12, .95 + .03 * (i % 3), 40, low=3000, length=200, fade=120),
    ]

# Inside or on top of a ventilation duct: the same shoes on a walkway of thin metal,
# with a large empty box booming underneath. Creeping leaves little but the boom.
SHEETS = [("steel_sheet_1", 163, .62), ("steel_sheet_2", 113, .58), ("steel_sheet_1", 793, .56),
          ("steel_sheet_2", 828, .64), ("steel_sheet_1", 1453, .6), ("steel_sheet_2", 1173, .54)]
STRIDES = [93, 1103, 2203, 3293, 4373, 5503]
for i, (sheet, start, speed) in enumerate(SHEETS):
    CUES[f"step_duct_{i}"] = [
        L("freesound/metal_walkway", 1, .74 + .02 * (i % 3), start=STRIDES[i], length=230, low=2600, fade=180),
        L("freesound/hollow_boom", .6, 1.35 - .06 * (i % 4), 3, start=18, length=420, low=500, fade=330),
        L(f"freesound/{sheet}", .5, speed, 2, start=start, length=220, low=2200, fade=190),
        L(STONE[i], .22, .85, low=3000),
    ]
    CUES[f"step_duct_soft_{i}"] = [
        L("freesound/hollow_boom", 1, 1.3 - .05 * (i % 4), start=18, length=420, low=380, fade=330),
        L("freesound/metal_walkway", .55, .66, start=STRIDES[i], length=200, low=900, fade=160),
        L(STONE[i], .22, .75, low=1100),
        L("freesound/hand_slides", .07, .7, 40, start=2290, length=180, low=2500, rise=20, fade=120),
    ]
# Now and then the sheet gives a little.
for i, (start, speed) in enumerate([(1100, 1.1), (2300, .95), (3500, 1.2)]):
    CUES[f"groan_{i}"] = [
        L("freesound/metal_creak", 1, speed, start=start, length=520, high=150, low=2400, rise=60, fade=330, end=speed * .8),
        L("freesound/ship_groan", .5, .9, 30, start=(3850, 8700, 10300)[i], length=400, high=120, low=1200, rise=60, fade=280),
    ]

# Looking through a stolen camera: its lens hunts for focus.
CUES |= {
    f"lens_{i}": [
        L("freesound/flash_switches", .5, .9, length=120, low=5000, fade=70),
        L("freesound/lens_focus", 1, .8, 30, start=start, length=360, low=6000, rise=30, fade=120),
    ]
    for i, start in enumerate((320, 1390, 2290))
}

# --- The grapple -----------------------------------------------------------

# Launch: a charge of compressed air, a bolt that slams back, and the claw ringing as it
# leaves the port.
CUES |= {
    f"cast_{i}": [
        L("freesound/air_burst", 1, speed, start=52, length=190, high=140, low=7000, fade=150),
        L("freesound/nail_gun", .75, .82 * speed, length=130, low=6500, fade=90),
        L("freesound/deep_thumps", .55, 1.7, 0, start=thump, length=240, low=380, fade=190),
        L(f"sfx100/{ring}", .32, 1.45 * speed, 14, high=900, length=420, fade=380),
        L("freesound/coil_release", .5, 1.3, 26, start=460, length=130, high=700, fade=60),
    ]
    for i, (speed, thump, ring) in enumerate([(1.25, 262, "metal_03"), (1.16, 3127, "metal_01"), (1.32, 6037, "metal_05")])
}
# The claw bites. Steel rings, concrete crumbles, wood splits, and a body hardly sounds.
CUES |= {
    f"bite_metal_{i}": [
        L("freesound/crane_bang", .8, 1.7 * speed, start=235, length=260, high=250, fade=220),
        L("freesound/climbing_gear", .8, 1.1 * speed, start=start, length=230, high=600, fade=160),
        L("metal100/metal_slam_01", .5, 1.5 * speed, 8, start=55, length=300, high=300, fade=240),
        L(f"sfx100/{ring}", .3, 1.1 * speed, 10, high=500, length=600, fade=540),
    ]
    for i, (speed, start, ring) in enumerate([(1, 4495, "metal_04"), (.92, 6255, "metal_03"), (1.08, 5985, "metal_05")])
}
CUES |= {
    f"bite_stone_{i}": [
        L("freesound/nail_gun", 1, .7 * speed, length=180, low=5200, fade=130),
        L(f"break75/{hit}", .7, 1.1 * speed, 2, start=10, length=260, low=6000, fade=200),
        L("freesound/climbing_gear", .45, 1.25, 12, start=start, length=130, high=1200, fade=90),
        L("break75/bfh1_rock_falling_01", .4, 1.15, 70, start=100, length=520, high=300, fade=300),
    ]
    for i, (speed, hit, start) in enumerate([(1, "bfh1_hit_02", 4495), (.9, "bfh1_hit_07", 6255), (1.1, "bfh1_hit_02", 5985)])
}
CUES |= {
    f"bite_wood_{i}": [
        L("freesound/plank_chain_smash", 1, 1.5 * speed, start=190, length=300, low=5500, fade=230),
        L("freesound/staple_gun", .6, .75 * speed, 0, start=118, length=110, low=5000, fade=70),
        L("freesound/chain_on_wood", .6, 1.1 * speed, 14, start=125, length=260, fade=180),
    ]
    for i, speed in enumerate((1, .9))
}
CUES |= {
    f"bite_soft_{i}": [
        L("freesound/glove_punch", 1, .85 * speed, length=180, low=2600, fade=120),
        L("freesound/fabric_flap", .5, 1.1 * speed, 10, start=130, length=220, low=5000, fade=160),
        L("freesound/climbing_gear", .28, 1.2 * speed, 16, start=4495, length=130, high=900, fade=90),
    ]
    for i, speed in enumerate((1, .9))
}
# The line snaps tight: a steel ruler over the edge of a table is the same thing in small,
# and a string gives it the note that dies away.
CUES |= {
    f"taut_{i}": [
        L("freesound/ruler_snap", 1, 1.5 * speed, start=918, length=330, high=120, low=5200, fade=230),
        L("freesound/string_twang", .5, .55 * speed, 0, start=0, length=620, high=90, low=2600, fade=540),
        L("freesound/jacket_on", .3, .8, 10, start=4250, length=170, low=3000, fade=110),
    ]
    for i, speed in enumerate((1, .92, 1.07))
}
# The fingers open and let go, and the line whips.
CUES |= {
    f"unhook_{i}": [
        L("freesound/coil_release", 1, speed, 0, start=700, length=170, high=300, fade=110),
        L("freesound/climbing_gear", .6, 1.3 * speed, 0, start=start, length=140, high=700, fade=90),
        L("freesound/whip_swish", .3, .8 * speed, 24, start=whip, length=260, high=400, low=7000, fade=170),
    ]
    for i, (speed, start, whip) in enumerate([(1, 4495, 985), (.92, 6255, 2540)])
}
# A claw that has missed: it rattles down with loose fingers, and is dragged over the ground.
CUES |= {
    f"clatter_{i}": [
        L("freesound/steel_junk_drop", .7, 1.35 * speed, 0, start=0, length=130, high=350, fade=100),
        L("freesound/climbing_gear", .9, 1.15 * speed, 26, start=start, length=230, high=700, fade=150),
        L("freesound/metal_taps", .5, 1.3 * speed, 74 + 18 * i, start=tap, length=170, high=800, fade=120),
        L("freesound/steel_chain_drop", .4, 1.5 * speed, 120 - 14 * i, start=20, length=150, high=900, fade=120),
    ]
    for i, (speed, start, tap) in enumerate([(1, 4495, 0), (.91, 6255, 480), (1.09, 5985, 680)])
}
CUES |= {
    f"scrape_{i}": [
        L("freesound/knife_scrape", 1, .62 * speed, 0, start=195, length=300, high=300, low=7000, rise=20, fade=140),
        L("freesound/crane_roll", .5, 1.7 * speed, 0, start=start, length=520, high=400, low=5000, rise=30, fade=260),
        L("freesound/climbing_gear", .25, .9 * speed, 60, start=gear, length=260, high=900, fade=200),
    ]
    for i, (speed, start, gear) in enumerate([(1, 1500, 5985), (.88, 2700, 4495), (1.1, 3600, 6255)])
}
# The arcade machine: one note. The game plays it higher and lower (cues.rs).
CUES |= {
    f"chip{name}_0": [
        L("synth/chip", 1, 1., start=0, length=length, low=5200, high=180, rise=2, fade=fade),
    ]
    for name, length, fade in (("", 95, 60), ("_long", 330, 240))
}
# The claw comes home: the last turns, and a bolt that holds it.
CUES |= {
    f"latch_{i}": [
        L("freesound/bullet_load", 1, .9 * speed, 0, start=95, length=170, low=8000, fade=90),
        L("freesound/staple_gun", .35, 1.2 * speed, 8, start=295, length=80, high=300, low=6000, fade=50),
        L("freesound/climbing_gear", .3, 1.5, 0, start=4495, length=110, high=1000, fade=70),
    ]
    for i, speed in enumerate((1, 1.08))
}

# --- The lens in the mask --------------------------------------------------

# A small turret swings in front of the eye, and glass drops into its seat. The gears are
# those of real cameras.
CUES["optic_on_0"] = [
    L("freesound/zoom_motor", .8, 1.5, 0, start=2030, length=260, high=350, low=7000, rise=10, fade=60),
    L("freesound/bullet_load", .5, 1.5, 150, start=95, length=110, high=500, low=8000, fade=70),
    L("freesound/autofocus", .5, 1.35, 156, start=4755, length=140, high=400, low=7000, fade=90),
]
CUES["optic_off_0"] = [
    L("freesound/zoom_motor", .6, 1.75, 0, start=200, length=190, high=350, low=5200, rise=8, fade=70, end=1.3),
    L("freesound/shutter", .5, 1.2, 105, length=110, high=300, low=5500, fade=80),
]
# One step: a tooth of the ring, and glass that slides.
CUES |= {
    f"optic_step_{i}": [
        L("freesound/zoom_motor", 1, 1.9 * speed, 0, start=start, length=46, high=500, low=8000, fade=14),
        L("freesound/autofocus", .55, 1.7 * speed, 4, start=2300 + i * 55, length=95, high=600, low=7000, rise=6, fade=60),
    ]
    for i, (speed, start) in enumerate([(1, 3170), (1.06, 3490), (.95, 3500)])
}

# --- Voices ----------------------------------------------------------------

# Helmet radio speech. Small speakers have no lows or highs, so the band is
# narrow, which also means these can be stored at a quarter of the usual rate.
RADIO_RATE = 11025
RADIO = {f"bark_{kind}_{i}": f"voices/{kind}_{i}" for i in range(3) for kind in (
    "curious", "investigate", "spotted", "lost", "search", "allclear",
    "bodyfound", "missing", "powerout", "report", "left", "right", "stairs", "exit", "push", "hold",
    "go", "shifts", "alone", "room", "call", "here", "silent", "wake")}
# The first takes of these three went wrong.
RADIO |= {f"bark_{kind}_0": f"voices/{kind}_3" for kind in ("right", "go")} | {"bark_wake_0": "voices/wake_5"}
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
    # Electricity. The coils in the ceiling of a gym with the lights on, once whole for
    # transformers and once without its lows for the buzz of thin tubes, and an old
    # transformer sizzling in an alley. Crickets sang along there, see CLEAN.
    "loop_mains": ("freesound/gym_lights", 11025, 3000, .9, 2.5, True),
    "loop_tubes": ("freesound/gym_lights", 22050, 7000, .9, 1.7, True),
    "loop_sizzle": ("freesound/sizzling_transformer", 22050, 9000, 1.4, 4.2, True),
    # An arc that keeps burning: a welding rod held just off the steel. SPLICE picks the
    # moments in which it burns. arcing.rs turns it on and off a hundred times a second.
    "loop_arc": ("freesound/welding_sparks", 22050, 9500, 0, None, True),
    # What a falling body hears: air tearing past an aircraft, and clothes flapping.
    "loop_rush": ("freesound/airflow", 22050, 8000, 0, 6, True),
    "loop_flap": ("freesound/cloth_flapping", 22050, 7000, .3, 5, True),
    # The winch of the grapple: a cordless drill that runs free, and wire that shakes on a
    # spool. winch.rs makes both as fast as the line really is.
    "loop_winch": ("freesound/drill_run", 22050, 8000, 1.1, 2.9, True),
    "loop_spool": ("freesound/wire_spool", 22050, 9500, .1, 2.9, True),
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

# What has to be taken out of a long recording before it is used: rumble of the
# room below the hum, and a cricket at 5.2 kHz with its overtone.
CLEAN = {
    "loop_arc": "highpass=f=180",
    "loop_flap": "highpass=f=220,highpass=f=220",
    "loop_mains": "highpass=f=75,highpass=f=75",
    "loop_spool": "highpass=f=250,highpass=f=250",
    "loop_winch": "highpass=f=70",
    "loop_tubes": "highpass=f=330,highpass=f=330,highpass=f=330",
    "loop_sizzle": "highpass=f=90,highpass=f=90," + ",".join(["bandreject=f=5200:t=h:w=900"] * 4 + ["lowpass=f=5500"] * 2),
}

# Only these parts of a recording are used, joined end to end: (start, length) in s.
SPLICE = {
    "loop_arc": [(1.75, .18), (2.01, .14), (2.3, .13), (2.53, .13), (2.88, .1), (3.08, .29), (3.65, .1), (4., .29)],
}

# --- Far away ---------------------------------------------------------------

# Things that happen somewhere else in the city, streets away. far.rs in the game lets
# them pass every now and then and moves them from one side to the other.
# name: (source, stored rate, start s, length s, speed, high-pass Hz, low-pass Hz,
#        seconds to come and go)
# All of them are a little slower than recorded, like bigger machines of the same kind.
FAR = {
    # A wail between the houses of a city, several streets off.
    "siren_far_0": ("freesound/siren_city", 11025, 4, 24, .94, 420, 2100, (3, 5)),
    # The slow wail of a European ambulance.
    "siren_far_1": ("freesound/siren_wail", 11025, .5, 18, .9, 400, 1900, (4, 4)),
    # Two tones in the streets of Florence, driving off.
    "siren_far_2": ("freesound/siren_florence", 11025, 2.4, 11.6, .88, 380, 2000, (1.5, 5)),
    # Two tones coming nearer, but never arriving.
    "siren_far_3": ("freesound/siren_two_tone", 11025, 0, 8.7, .84, 380, 1800, (3, 1.6)),
    # Wail, yelp at a crossing, wail.
    "siren_far_4": ("freesound/siren_passing", 11025, 2, 24, .92, 420, 1900, (3, 5)),
    # A fire engine between the towers of Sydney.
    "siren_far_5": ("freesound/siren_fire_truck", 11025, 3, 15.5, .9, 380, 1900, (2, 4)),
    # A train on a bridge, heard from below, and the horn of another one miles away.
    "far_train": ("freesound/tram_bridge", 8000, .5, 18, .88, 60, 900, (3, 4)),
    "far_horn": ("freesound/train_horn_far", 8000, .5, 15.5, .86, 180, 1300, (1, 1.5)),
    # A dog that has heard something, and a heavy aircraft low over the clouds.
    "far_dog": ("freesound/dog_across_street", 11025, 5.6, 8, .95, 300, 1800, (.05, .4)),
    "far_jet": ("freesound/jet_overhead", 5512, 0, 24, .72, 45, 520, (4, 7)),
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
def chip():
    """A pulse wave, a quarter up and the rest down: the voice of old arcade machines."""
    tone, size = 523.25, round(RATE * .5)
    def wave(t):
        # Built from its overtones, or it would whistle above what the rate can hold.
        return sum(math.sin(math.pi * n / 4) / n * math.cos(math.tau * tone * n * t) for n in range(1, 13))
    return array("f", (wave(i / RATE) * math.exp(-5.5 * i / RATE) * .5 for i in range(size)))


SYNTHS = {"thump": thump, "chip": chip}

# --- Signal helpers --------------------------------------------------------


def find(source):
    """Locate the recording behind a source name, whatever its file type."""
    pack, name = source.split("/")
    folder = pack if pack in ("kenney", "voices") else f"sounds/{pack}"
    for suffix in (".ogg", ".flac", ".wav"):
        path = source_path(ROOT / "source" / folder / (name + suffix))
        if path.is_file():
            return path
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


def damage(data, layer):
    """Break a piece the way a failing machine would: stutter, hum, coarse steps."""
    if layer["stutter"]:
        size, times = round(layer["stutter"][0] * RATE / 1000), layer["stutter"][1]
        # Each repeat fades over 1 ms at both ends. A bare cut would click.
        soft = RATE // 1000
        pieces = [data[i:i + size] for i in range(0, len(data) - size + 1, size)]
        data = array("f", (x * min(1., i / soft, (size - 1 - i) / soft)
                           for piece in pieces for _ in range(times) for i, x in enumerate(piece)))
    if layer["ring"]:
        turn = math.tau * layer["ring"] / RATE
        data = array("f", (x * math.sin(turn * i) for i, x in enumerate(data)))
    if layer["crush"]:
        steps, hold = layer["crush"]
        top = max(map(abs, data)) or 1.
        rough = [round(data[i - i % hold] / top * steps) / steps * top for i in range(len(data))]
        # The steps keep their character without their hiss.
        data = ffmpeg(["-f", "f32le", "-ar", str(RATE), "-i", "-", "-af", "lowpass=f=5000", "-ar", str(RATE)], rough)
    return data


def combine(layers):
    """Trim, retune, delay and add the layers of one sound."""
    out = []
    for layer in layers:
        if layer["source"] is None:
            first, count = (round(layer[k] * RATE / 1000) for k in ("delay", "length"))
            edge = RATE // 700
            for i in range(max(0, first - edge), min(len(out), first + count + edge)):
                out[i] *= min(1., max(first - i, i - first - count, 0) / edge)
            continue
        data = decode(layer["source"], RATE, layer["low"], layer["high"])
        start = onset(data, RATE) if layer["start"] is None else round(layer["start"] * RATE / 1000)
        stop = len(data) if layer["length"] is None else start + round(layer["length"] * RATE / 1000)
        data = data[start:stop]
        if layer["reverse"]:
            data = data[::-1]
        data = damage(data, layer)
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


def bed(source, rate, low, start, length, loops, clean=None, parts=None):
    """Prepare a long recording, hiding the seam if it repeats."""
    data = [x for part in source.split("+") for x in decode(part, rate, low)]
    if clean:
        data = ffmpeg(["-f", "f32le", "-ar", str(rate), "-i", "-", "-af", clean, "-ar", str(rate)], data)
    if parts:
        data = splice(data, rate, parts)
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


def far(source, rate, start, length, speed, high, low, edges):
    """Something heard from streets away. Its treble is gone, its loudness is evened
    out (the game lets it come and go), and the fronts of the towers answer."""
    data = decode(source, round(rate / speed))
    first = round(start * rate / speed)
    data = data[first:first + round(length * rate / speed)]
    # Follow the loudness over about a second, forwards and backwards, and take back
    # most of the difference between near and far.
    level, slow = [abs(x) for x in data], 1 / (.8 * rate)
    for order in (range(len(data)), range(len(data) - 1, -1, -1)):
        follow = sum(level[i] for i in order[:rate]) / rate
        for i in order:
            follow += (level[i] - follow) * slow
            level[i] = follow
    top = max(level)
    data = [x * (top / max(l, top * .02)) ** .6 for x, l in zip(data, level)]
    rise, fall = (edge * rate for edge in edges)
    ease = lambda x: .5 - .5 * math.cos(math.pi * min(1., x))
    data = [x * ease(i / rise) * ease((len(data) - 1 - i) / fall) for i, x in enumerate(data)]
    # The echo comes back from several walls, duller than what left, and outlasts it.
    # Each filter is used twice, so that nothing of the near is left.
    cut = f"highpass=f={high},highpass=f={high},lowpass=f={low},lowpass=f={low}"
    street = (f"[0]apad=pad_dur=2.2,{cut},asplit[a][b];"
              f"[b]aecho=1:1:230|410|670|1090|1530:.5|.42|.34|.24|.14,lowpass=f={low * .55:.0f}[c];"
              "[a][c]amix=inputs=2:normalize=0:weights=1 .5")
    data = ffmpeg(["-f", "f32le", "-ar", str(rate), "-i", "-", "-filter_complex", street, "-ar", str(rate)], data)
    return [x * min(1., i / 60, (len(data) - 1 - i) / (rate * .8)) for i, x in enumerate(data)]


def splice(data, rate, parts):
    """Join parts of a recording, each sliding into the next over 12 ms."""
    out, blend = [], round(.012 * rate)
    for start, length in parts:
        piece = data[round(start * rate):round((start + length) * rate)]
        for i in range(blend if out else 0):
            angle = math.pi / 2 * i / blend
            out[i - blend] = out[i - blend] * math.cos(angle) + piece[i] * math.sin(angle)
        out.extend(piece[blend:] if out else piece)
    return out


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


def read_bank(path):
    """The clips of a finished bank by name: rate and samples."""
    data = path.read_bytes()
    count, = struct.unpack_from("<I", data, 4)
    body, clips = 8 + 36 * count, {}
    for i in range(count):
        label, rate, first, length = struct.unpack_from("<24s3I", data, 8 + 36 * i)
        samples = array("h", data[body + 2 * first:body + 2 * (first + length)])
        if sys.byteorder != "little":
            samples.byteswap()
        clips[label.rstrip(b"\0").decode()] = rate, samples
    return clips


if __name__ == "__main__":
    destination = ROOT / "sfx"
    done = read_bank(destination / "bank.bin") if "--new" in sys.argv[1:] else {}
    if not done:
        fetch(check_only=True)
    clips = {}

    def make(name, rate, samples):
        clips[name] = done.get(name) or (rate, samples())

    for name, layers in CUES.items():
        make(name, RATE, lambda: quantize(combine(layers), RATE, BALANCE.get(family(name))))
    for name, source in RADIO.items():
        make(name, RADIO_RATE, lambda: quantize(radio(source), RADIO_RATE))
    for name, (source, rate, low, start, length, loops) in BEDS.items():
        make(name, rate, lambda: quantize(bed(source, rate, low, start, length, loops, CLEAN.get(name), SPLICE.get(name)), rate, BALANCE.get(name)))
    for name, (source, rate, *how) in FAR.items():
        make(name, rate, lambda: quantize(far(source, rate, *how), rate, BALANCE.get(name, BALANCE.get(family(name)))))
    destination.mkdir(exist_ok=True)
    write_bank(clips, destination / "bank.bin")
