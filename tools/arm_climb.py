"""How the fingers hold on to things while climbing: ladders, pipes, chains, ropes, ledges.

pack_player.py writes these clips to null_climb.nac, src/arm_climb.rs plays them. Both
sides list the names in the same order.

    blender -b --factory-startup --disable-autoexec -P tools/pack_player.py -- SOURCE climb

Only the fingers count here. Where the hands are is not a clip: src/holds.rs knows every
rung and every ledge, and src/grasp.rs bends the arms until the hands are there.

The place of the thing in the hand is printed while this runs. SEATS in src/grasp.rs has
the same numbers.
"""

from hand_rig import ALONG, PALM, SIDE, Edge, cascade
from player_poses import hold

NAMES = ["rung", "pipe", "chain", "edge", "flat", "open"]
# Half the thickness of what there is to hold on to, in metres.
RUNG, PIPE, CHAIN = 0.0155, 0.060, 0.026


def shapes(arms):
    """Everything there is to climb, and where it lies in the hand."""
    # The top of the ledge is under the fingers, the wall in front of the palm.
    edge = Edge(ALONG * 0.108 + PALM * 0.022, ALONG, -PALM)
    return {"rung": arms.bar(RUNG, at=0.084), "pipe": arms.bar(PIPE, at=0.080),
            "chain": arms.bar(CHAIN, at=0.080), "edge": edge}


def grips(arms):
    """The hand around all of that, pressed on a surface, and on its way to the next hold."""
    out = {}
    for name, shape in shapes(arms).items():
        if name != "edge":
            print(f"  {name}: {shape.at.round(4)} from the wrist")
            # Around a pipe the thumb goes the other way, straight across the front of it.
            # Pointing up along the pipe it would look like a thumbs up.
            goal = ALONG * 0.002 + SIDE * 0.022 + PALM * 0.100 if name == "pipe" else None
            out[name] = arms.wrap(shape, goal=goal)
    # On a ledge the finger tips lie flat on the top. No search finds that.
    out["edge"] = arms.fingers([(22, 72, -4), (18, 76, -4), (22, 72, -4), (28, 62, 0)], 3, (-6, 6, 4, 8))
    # The whole weight on the palm: fingers long and apart, the thumb to the side.
    out["flat"] = arms.fingers(cascade((-4, 0), (7, 12), 0.5), 6, (-2, 22, 0, 4))
    # Reaching: the hand is open but already has the shape of what it is about to grab.
    out["open"] = arms.fingers(cascade((4, 12), (24, 34), 0.6), 5, (14, 20, 4, 8))
    return out


def clips(arms, stand):
    held = grips(arms)
    out = {}
    for name in NAMES:
        p = stand.copy()
        for s in "LR":
            p.fingers(s, held[name])
        out[name] = hold(p)
    return out
