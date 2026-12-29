"""Skeleton math and FBX sampling, shared by the avatar packer and pose library.

How the character tools fit together:

    fetch_actors.py   downloads the pinned Rocketbox files listed in actors.json
    actor_rig.py      (this file) the reduced skeleton, rotation helpers, IK, and
                      reading motion capture out of the FBX files
    actor_poses.py    builds every animation clip, from mocap or by hand
    pack_actors.py    the entry point. Converts meshes and textures, then writes
                      the packed files that src/actor.rs loads

Two spaces matter here. Blender is Z up and the avatars face -Y. The game is
Y up and characters face +Z, with +X on the character's left. Everything is
converted to game space as it is read, so all later code uses game space.

Retargeting: every Rocketbox avatar uses the same bone layout, but the limb
lengths differ. A clip therefore stores only each bone's rotation relative to
its parent, plus one pelvis position. Those rotations are then replayed on an
avatar's own bone lengths, so one walk cycle fits every body.

Rotations are 3x3 matrices while editing and (x, y, z, w) quaternions in clips.
"""

import math

import bpy
import numpy as np

# Blender axes to game axes: x stays, Blender z becomes y, Blender -y becomes z.
G = np.array([[1, 0, 0], [0, 0, 1], [0, -1, 0]], float)

# Pelvis height of the shared animation rig when standing, in metres. Pelvis
# positions are scaled by (avatar pelvis height / HIP) when played back.
HIP = 0.895

# The runtime skeleton, parents before children. The source has 80 bones, mostly
# for facial animation. 34 keep the shader's uniform array small, and the
# difference is not visible at gameplay distances.
BONES = ["Pelvis", "Spine", "Spine1", "Spine2", "Neck", "Head"]
for side in "LR":
    BONES += [f"{side} {n}" for n in (
        "Clavicle", "UpperArm", "Forearm", "Hand",
        "Finger0", "Finger01", "Finger1", "Finger11", "Finger2", "Finger21")]
for side in "LR":
    BONES += [f"{side} {n}" for n in ("Thigh", "Calf", "Foot", "Toe0")]
INDEX = {n: i for i, n in enumerate(BONES)}

# Parent of each bone. Two links are unusual but come from the source rig: the
# collarbones hang off the neck, and the thighs hang off the lowest spine bone.
PARENT = {"Pelvis": None, "Spine": "Pelvis", "Spine1": "Spine", "Spine2": "Spine1",
          "Neck": "Spine2", "Head": "Neck"}
for s in "LR":
    for a, b in [("Clavicle", None), ("UpperArm", "Clavicle"), ("Forearm", "UpperArm"),
                 ("Hand", "Forearm"), ("Finger0", "Hand"), ("Finger01", "Finger0"),
                 ("Finger1", "Hand"), ("Finger11", "Finger1"), ("Finger2", "Hand"),
                 ("Finger21", "Finger2"), ("Thigh", None), ("Calf", "Thigh"),
                 ("Foot", "Calf"), ("Toe0", "Foot")]:
        PARENT[f"{s} {a}"] = f"{s} {b}" if b else ("Neck" if a == "Clavicle" else "Spine")
PARENTS = [-1 if PARENT[n] is None else INDEX[PARENT[n]] for n in BONES]
assert all(p < i for i, p in enumerate(PARENTS)), "parents must come first"

# Finger bones we drop, and the kept bone that carries their vertices instead.
# Ring and little fingers follow the middle finger because they curl around
# almost the same axis.
FOLD = {"Finger02": "Finger01", "Finger12": "Finger11", "Finger22": "Finger21",
        "Finger3": "Finger2", "Finger31": "Finger21", "Finger32": "Finger21",
        "Finger4": "Finger2", "Finger41": "Finger21", "Finger42": "Finger21"}


def runtime_bone(name):
    """Index of the kept bone that should move vertices weighted to `name`."""
    n = name.removeprefix("Bip01 ")
    if n in INDEX:
        return INDEX[n]
    if n[:2] in ("L ", "R ") and n[2:] in FOLD:
        return INDEX[n[:2] + FOLD[n[2:]]]
    return INDEX["Head"]  # Everything else is a facial bone.


def quat(m):
    """Quaternion (x, y, z, w) of a rotation matrix."""
    t = np.trace(m)
    if t > 0:
        s = math.sqrt(t + 1) * 2
        q = [(m[2, 1] - m[1, 2]) / s, (m[0, 2] - m[2, 0]) / s, (m[1, 0] - m[0, 1]) / s, s / 4]
    else:
        # Near half turns, divide by the largest component to stay accurate.
        i = int(np.argmax(np.diag(m)))
        j, k = (i + 1) % 3, (i + 2) % 3
        s = math.sqrt(max(1e-12, 1 + m[i, i] - m[j, j] - m[k, k])) * 2
        q = [0, 0, 0, (m[k, j] - m[j, k]) / s]
        q[i], q[j], q[k] = s / 4, (m[j, i] + m[i, j]) / s, (m[k, i] + m[i, k]) / s
    return np.array(q) / np.linalg.norm(q)


def matrix(q):
    """Rotation matrix of a unit quaternion."""
    x, y, z, w = q
    return np.array([
        [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
        [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
        [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])


def unit(v):
    """Direction of v, safe for zero length."""
    v = np.asarray(v, float)
    return v / max(1e-9, np.linalg.norm(v))


def turn(axis, degrees):
    """Rotation about an axis, counter-clockwise looking down the axis."""
    a = unit(axis)
    s = math.sin(math.radians(degrees) / 2)
    return matrix(np.array([*(a * s), math.cos(math.radians(degrees) / 2)]))


def between(a, b):
    """Shortest rotation taking direction a to direction b."""
    a, b = unit(a), unit(b)
    q = np.array([*np.cross(a, b), 1 + a @ b])
    return np.eye(3) if np.linalg.norm(q) < 1e-6 else matrix(q / np.linalg.norm(q))


def nlerp(a, b, t):
    """Blend quaternions. q and -q are the same rotation, so take the short way."""
    b = np.where((a * b).sum(-1, keepdims=True) < 0, -b, b)
    q = a * (1 - t) + b * t
    return q / np.linalg.norm(q, axis=-1, keepdims=True)


def orthonormal(m):
    """Nearest pure rotation, removing the 0.01 scale these FBX files carry."""
    u, _, v = np.linalg.svd(m)
    return u @ v


def load(path):
    """Import one FBX into an empty scene and return its armature."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.import_scene.fbx(filepath=str(path))
    return next(o for o in bpy.data.objects if o.type == "ARMATURE")


def bones_world(arm, posed):
    """Rotation and position of every kept bone in game space, in metres.

    posed=True reads the current animation frame, False the rest (bind) pose.
    """
    base = np.array(arm.matrix_world)
    rot, pos = [], []
    for n in BONES:
        name = "Bip01 " + n
        local = arm.pose.bones[name].matrix if posed else arm.data.bones[name].matrix_local
        m = base @ np.array(local)
        rot.append(G @ orthonormal(m[:3, :3]))
        pos.append(G @ m[:3, 3])
    return np.array(rot), np.array(pos)


class Skeleton:
    """A bind pose: where each bone sits in the unposed mesh.

    rot, pos   world rotation and position per bone
    offset     position in the parent's frame, i.e. the limb lengths
    index      number of each bone by name, and `parents` what it hangs from. Only the
               arms of the first person have more bones than BONES, see hand_rig.py
    """

    def __init__(self, rot, pos, index=INDEX, parents=PARENTS):
        self.rot, self.pos, self.index, self.parents = rot, pos, index, parents
        self.offset = np.array([
            pos[i] if p < 0 else rot[p].T @ (pos[i] - pos[p]) for i, p in enumerate(parents)])


class Pose:
    """One body position: a rotation per bone relative to its parent, plus the
    pelvis position. Methods take world-space targets and solve for the
    local rotations, which makes hand-authored poses readable.
    """

    def __init__(self, skeleton, q, root):
        self.s, self.q, self.root = skeleton, np.array(q), np.array(root, float)

    def copy(self):
        """Independent copy, so the next key pose can start from this one."""
        return type(self)(self.s, self.q, self.root)

    def world(self):
        """Walk from the pelvis outward, accumulating parent transforms."""
        rot, pos = [], []
        for i, p in enumerate(self.s.parents):
            m = matrix(self.q[i])
            rot.append(m if p < 0 else rot[p] @ m)
            pos.append(self.root if p < 0 else pos[p] + rot[p] @ self.s.offset[i])
        return np.array(rot), np.array(pos)

    def at(self, name):
        """World position of a joint."""
        return self.world()[1][self.s.index[name]]

    def orient(self, name, r):
        """Give a bone the world rotation r. Its children follow."""
        i = self.s.index[name]
        up = self.s.parents[i]
        parent = self.world()[0][up] if up >= 0 else np.eye(3)
        self.q[i] = quat(parent.T @ r)

    def rotate(self, name, axis, degrees):
        """Turn a bone about a world axis through its own joint."""
        self.orient(name, turn(axis, degrees) @ self.world()[0][self.s.index[name]])

    def reach(self, chain, target, pole, keep=True):
        """Two-bone IK: put the end of a limb at a target.

        The three joints form a triangle with known side lengths, so the law of
        cosines gives the elbow or knee. `pole` picks which way it bends. With
        keep, the hand or foot holds its world orientation.
        """
        a, b, c = (self.s.index[n] for n in chain)
        rot, pos = self.world()
        end = rot[c]
        l1, l2 = np.linalg.norm(pos[b] - pos[a]), np.linalg.norm(pos[c] - pos[b])
        line = np.asarray(target, float) - pos[a]
        # Stop just short of a locked limb, where the bend direction is lost.
        d = min(np.linalg.norm(line), (l1 + l2) * 0.9995)
        u = unit(line)
        x = (l1 * l1 - l2 * l2 + d * d) / (2 * d)
        h = math.sqrt(max(0, l1 * l1 - x * x))
        side = np.asarray(pole, float)
        side = unit(side - u * (side @ u))
        elbow = pos[a] + u * x + side * h
        self.orient(chain[0], between(pos[b] - pos[a], elbow - pos[a]) @ rot[a])
        rot, pos = self.world()
        self.orient(chain[1], between(pos[c] - pos[b], pos[a] + u * d - pos[b]) @ rot[b])
        if keep:
            self.orient(chain[2], end)

    def arm(self, s, target, pole, keep=False):
        """Move wrist s ("L" or "R") to a target, elbow towards pole."""
        self.reach([f"{s} UpperArm", f"{s} Forearm", f"{s} Hand"], target, pole, keep)

    def leg(self, s, target, pole=(0, 0, 1)):
        """Move ankle s to a target, knee towards pole."""
        self.reach([f"{s} Thigh", f"{s} Calf", f"{s} Foot"], target, pole, True)

    def fist(self, s, degrees, thumb=25):
        """Curl the fingers of hand s by `degrees` per joint."""
        _, pos = self.world()
        h = self.s.index[f"{s} Hand"]
        along = unit(pos[self.s.index[f"{s} Finger2"]] - pos[h])
        across = unit(pos[self.s.index[f"{s} Finger1"]] - pos[self.s.index[f"{s} Finger2"]])
        # The thumb points to the palm side, which tells us the curl direction
        # for either hand without a left/right special case.
        palm = unit(pos[self.s.index[f"{s} Finger01"]] - pos[self.s.index[f"{s} Finger0"]])
        axis = np.cross(along, palm - along * (palm @ along))
        axis = unit(across * np.sign(across @ axis))
        for n, k in [("Finger1", 1), ("Finger11", 1.15), ("Finger2", 1.05), ("Finger21", 1.2)]:
            self.rotate(f"{s} {n}", axis, degrees * k)
        self.rotate(f"{s} Finger0", axis, thumb * 0.5)
        self.rotate(f"{s} Finger01", axis, thumb)


class Clip:
    """An animation.

    q       frames x bones x 4 local quaternions
    root    frames x 3 pelvis positions in metres, on the shared rig
    fps     frame rate, lower for slow clips to save space
    loop    True to wrap around, False to hold the last frame
    stride  metres covered per loop for walk-like clips, otherwise 0
    """

    def __init__(self, q, root, fps, loop, stride=0.0):
        self.q, self.root = np.array(q), np.array(root)
        self.fps, self.loop, self.stride = fps, loop, stride


def sample(path, step=1, loop=True):
    """Read a mocap FBX as a Clip, keeping every `step`th frame of 30 Hz data.

    Walk cycles move forward through the scene. We subtract that travel at a
    constant speed and remember its length as the stride. The game moves the
    character itself and advances the cycle by distance / stride, so a planted
    foot moves back exactly as fast as the body moves forward and never skates.
    """
    arm = load(path)
    first, end = (int(x) for x in arm.animation_data.action.frame_range)
    q, root = [], []
    for f in range(first, end + 1, step):
        bpy.context.scene.frame_set(f)
        rot, pos = bones_world(arm, True)
        q.append([quat(rot[i] if p < 0 else rot[p].T @ rot[i]) for i, p in enumerate(PARENTS)])
        root.append(pos[0])
    q, root = np.array(q), np.array(root)
    # Keep neighbouring frames in the same quaternion hemisphere for blending.
    for i in range(1, len(q)):
        q[i] *= np.where((q[i] * q[i - 1]).sum(-1, keepdims=True) < 0, -1, 1)
    n = len(q) - 1
    travel = root[-1] - root[0]
    stride = travel[2] if abs(travel[2]) > 0.5 else 0.0
    if stride:
        root -= np.linspace(0, 1, n + 1)[:, None] * np.array([travel[0], 0, travel[2]])
        root[:, 2] -= root[:, 2].mean()
    if loop:
        # Mocap never ends exactly where it began. Ease the last few frames
        # into frame 0, then drop the duplicate so the loop has no pause.
        w = min(n, max(4, 12 // step))
        for k in range(w + 1):
            t = k / w
            t = t * t * (3 - 2 * t)
            i = n - w + k
            q[i] = nlerp(q[i], q[0], t)
            root[i] = root[i] * (1 - t) + root[0] * t
        q, root = q[:-1], root[:-1]
    return Clip(q, root, 30 / step, loop, stride)


def tween(keys, duration, fps=30, loop=False):
    """Clip from hand-made keys: (seconds, Pose) or (seconds, Pose, easing).

    The easing describes the move into that key. "in" accelerates, like a falling
    body. "out" decelerates, like a recoil. "even" passes through at one speed. The
    default does both.
    """
    times = [k[0] for k in keys]
    q, root = [], []
    for i in range(int(round(duration * fps)) + (0 if loop else 1)):
        t = i / fps
        k = next((j for j, u in enumerate(times) if u > t), len(keys)) - 1
        k = max(0, min(len(keys) - 2, k))
        a, b = keys[k], keys[k + 1]
        u = min(1, max(0, (t - a[0]) / (b[0] - a[0])))
        ease = b[2] if len(b) > 2 else "smooth"
        u = {"smooth": u * u * (3 - 2 * u), "in": u * u, "out": 1 - (1 - u) ** 2, "even": u}[ease]
        q.append(nlerp(a[1].q, b[1].q, u))
        root.append(a[1].root * (1 - u) + b[1].root * u)
    return Clip(q, root, fps, loop)
