"""Build the machines of the company and pack them into one file.

    blender -b --factory-startup --disable-autoexec -P tools/pack_machines.py -- [--quick] [--keep-paint]

Needs nothing but the scripts: the shapes come from tools/machine_shapes.py, the paint from
tools/guard_paint.py, and the rest of the work is done by tools/pack_guards.py, whose top
explains the layout. assets/packed/machines.nac is the same kind of file as security.nac, with
machines in the place of people and parts that turn in the place of bones.
"""

from pathlib import Path
import struct
import sys
import time
from types import SimpleNamespace

import bpy
import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import machine_shapes  # noqa: E402
import pack_guards as guards  # noqa: E402
from actor_rig import BONES, HIP  # noqa: E402

SIDE = 2048     # Size of both pictures.
guards.WIDE, guards.HIGH, guards.GEAR = SIDE, SIDE, (0, 0, SIDE)
# Rotors that stand still, and what one sees of them when they do not (actor.frag).
guards.KINDS |= {"blur": 45, "blade": 50}


def main():
    start = time.time()
    tell = lambda what: print(f"{time.time() - start:6.1f} s  {what}")
    for ob in list(bpy.data.objects):
        bpy.data.objects.remove(ob)
    still = SimpleNamespace(rot=np.repeat(np.eye(3)[None], len(BONES), 0), pos=np.zeros((len(BONES), 3)), offset=np.zeros((len(BONES), 3)))
    still.pos[0][1] = HIP
    all_ = [(guards.Person(name, still), make()) for name, make in machine_shapes.KINDS.items()]
    gear = guards.Gear(all_)
    tell("parts are unwrapped")
    color = np.zeros((SIDE, SIDE, 4), np.float32)
    surface = np.zeros((SIDE, SIDE, 4), np.float32)
    gear.paint(color, surface)
    tell("parts are painted")
    gear.dress()
    data = struct.pack("<4s4I", b"NAG2", SIDE, SIDE, guards.MIPS, len(all_))
    for who, _ in all_:
        data += who.pack(0.0)
    data += guards.compress(color) + guards.compress(surface)
    (guards.OUT / "machines.nac").unlink(missing_ok=True)  # It may be a link to a shared file.
    (guards.OUT / "machines.nac").write_bytes(data)
    print(f"machines.nac: {len(data) / 1e6:.1f} MB")


if __name__ == "__main__":
    main()
