"""Both arms in front of the camera while climbing: ladders, pipes, ropes and ledges.

pack_player.py writes these clips to null_climb.nac, src/arm_climb.rs plays them. Both
sides list the names in the same order. The body seen from outside has its own climbing
clip, climb() in player_poses.py. Its hands go to the same places.

    blender -b --factory-startup --disable-autoexec -P tools/pack_player.py -- SOURCE climb

Places are in metres on the rig, feet near the origin, +x to the left and +z towards the
wall. The camera is at EYE.
"""

from actor_poses import hand
from actor_rig import tween
from hand_rig import ALONG, PALM, Edge
from player_poses import LEDGE, hold

NAMES = ["reach", "rung", "pipe", "ledge"]
# Half the thickness of what there is to hold on to, in metres.
RUNG, PIPE = 0.0175, 0.05


def shapes(arms):
    """Everything there is to climb, and where it lies in the hand."""
    # The top of the ledge is under the fingers, the wall in front of the palm.
    ledge = Edge(ALONG * 0.108 + PALM * 0.022, ALONG, -PALM)
    return {"rung": arms.bar(RUNG, at=0.084), "pipe": arms.bar(PIPE, at=0.080), "ledge": ledge}


def grips(arms):
    """Both hands around all of that."""
    out = {name: arms.wrap(shape) for name, shape in shapes(arms).items() if name != "ledge"}
    # On a ledge the finger tips lie flat on the top. No search finds that.
    out["ledge"] = arms.fingers([(22, 72, -4), (18, 76, -4), (22, 72, -4), (28, 62, 0)], 3, (-6, 6, 4, 8))
    return out


def reach(stand, held):
    """Hands on an edge in front of the player. Frame i shows it at the height
    LEDGE * (1 - i / 19) above the feet, as in the clip of the whole body. The game picks
    a frame for each hand by how high its hold is."""
    keys = []
    # Height of the hold, and how far ahead the hands are.
    for h, ahead in ((LEDGE, 0.32), (1.45, 0.29), (1.00, 0.28), (0.55, 0.34), (0.22, 0.34), (0.0, 0.32)):
        p = stand.copy()
        for s, x in (("L", 1), ("R", -1)):
            p.arm(s, (x * 0.25, min(h + 0.05, 1.93), ahead), (x * 1.0, -0.5, -0.7))
            hand(p, s, (-x * 0.1, 0.05, 1), (-x, 0, 0.1))
            p.fingers(s, held)
        keys.append(((LEDGE - h) / LEDGE, p))
    return tween(keys, 1.0, 19)


def clips(arms, stand):
    held = grips(arms)
    # Only the fingers of the other three are used, on both hands.
    out = {"reach": reach(stand, held["rung"])}
    for name in NAMES[1:]:
        p = stand.copy()
        for s in "LR":
            p.fingers(s, held[name])
        out[name] = hold(p)
    assert list(out) == NAMES
    return out
