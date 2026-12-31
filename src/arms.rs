//! The player's arms in front of the camera: a skeleton of their own with five real
//! fingers per hand.
//!
//! Everybody in the game has the same 34 bones, with thumb, index finger and one claw
//! for the other three. These arms have the same 34 in the same places and 18 more: the
//! nine finger joints per hand that are missing there. A pose of them is an [`ArmPose`].
//!
//! Three files decide what the arms do. They never touch the same arm at the same time,
//! so each can be changed without looking at the others:
//!
//! * arm_right.rs   the blade, bottles and cans     tools/arm_right.py   null_right.nac
//! * arm_left.rs    at rest, launcher, powers       tools/arm_left.py    null_left.nac
//! * arm_climb.rs   both hands on ladders and pipes tools/arm_climb.py   null_climb.nac
//!
//! The last one only closes the fingers. Where a hand holds on is decided in holds.rs,
//! and grasp.rs bends the arm to get there.
//!
//! `Hero::raise` in hero.rs puts them together and hangs them in front of the eyes.
use super::*;

#[path = "arm_climb.rs"]
mod climb;
#[path = "arm_left.rs"]
mod left;
#[path = "arm_right.rs"]
mod right;

/// Finger joints per hand that only these arms have.
const MORE: usize = 9;
/// Bones of the arms: those of everybody, then the new finger joints of the left hand,
/// then those of the right hand. The order is JOINTS in tools/hand_rig.py.
pub(in super::super) const JOINTS: usize = BONES + 2 * MORE;
/// Where an arm begins, at the collarbone. Functions here take one of these.
pub(super) const LEFT: usize = Bone::L_ARM;
pub(super) const RIGHT: usize = Bone::R_ARM;

pub(super) type ArmPose = PoseOf<JOINTS>;
type ArmClips = LibraryOf<JOINTS>;

/// The joints of every finger from the knuckle outwards, thumb first. Everybody has
/// three fingers with two joints, these arms five with three.
pub(super) fn fingers<const N: usize>(arm: usize) -> &'static [&'static [usize]] {
    match (N > BONES, arm == LEFT) {
        (false, true) => &[&[10, 11], &[12, 13], &[14, 15]],
        (false, false) => &[&[20, 21], &[22, 23], &[24, 25]],
        (true, true) => &[&[10, 11, 34], &[12, 13, 35], &[14, 15, 36], &[37, 38, 39], &[40, 41, 42]],
        (true, false) => &[&[20, 21, 43], &[22, 23, 44], &[24, 25, 45], &[46, 47, 48], &[49, 50, 51]],
    }
}
/// Every bone of an arm from `from` outwards: 0 is the collarbone, 1 the upper arm, 2 the
/// forearm, 3 the hand, 4 only the fingers.
pub(super) fn arm_bones<const N: usize>(arm: usize, from: usize) -> impl Iterator<Item = usize> + Clone {
    let first = BONES + if arm == LEFT { 0 } else { MORE };
    let more = if N > BONES { first..first + MORE } else { 0..0 };
    (arm + from..arm + 10).chain(more)
}

impl<const N: usize> PoseOf<N> {
    /// Lay one arm of another pose over this one, `w` of the way, fingers included.
    pub(super) fn lay(&mut self, over: &Self, arm: usize, w: f32) {
        self.lay_from(over, arm, 0, w);
    }
    /// The same for the fingers alone. The arm stays where it is.
    pub(super) fn lay_fingers(&mut self, over: &Self, arm: usize, w: f32) {
        self.lay_from(over, arm, 4, w);
    }
    fn lay_from(&mut self, over: &Self, arm: usize, from: usize, w: f32) {
        if w > 0.001 {
            for b in arm_bones::<N>(arm, from) {
                self.turn[b] = self.turn[b].mix(over.turn[b], w);
            }
        }
    }
}

/// Where in the cycle of the steps the right fist is in front, in radians. The left one is
/// at the back then, whether the legs jog or sprint.
pub(super) const FRONT: f32 = 0.38;

/// The small movements of an arm that has nothing to do: up and down, left and right, about
/// -1..1 each. Slow, and without any pattern that one could notice. `k` makes a difference
/// between the arms, so that they do not move together.
pub(super) fn drift(t: f32, k: f32) -> [f32; 2] {
    let wave = |a: f32, b: f32| ((t * a + k * 1.9).sin() + (t * b + k * 4.1).sin() * 0.6) / 1.6;
    [wave(0.83, 1.94), wave(0.57, 1.41)]
}

/// What the hands are busy with right now, 0..1 each. All three files start from this.
struct Deeds {
    /// Running fast, sneaking.
    dash: f32,
    sneak: f32,
    /// Hanging on something: arms out of the way, unless they have something to do.
    hang: f32,
    /// One cut, one shot, one power (but not Impulse, which has its own gesture).
    cut: f32,
    shot: f32,
    cast: f32,
    /// Impulse, see shove.rs.
    shove: f32,
}
impl Deeds {
    fn of(g: &Game) -> Self {
        let p = &g.poise;
        let [shot, cast, shove] = left::busy(p);
        Self {
            dash: smooth(p.rush),
            sneak: smooth(p.crept),
            hang: smooth(p.hung),
            cut: p.cuts.weight(p.swing),
            shot,
            cast,
            shove,
        }
    }
}

/// The arms, loaded once.
pub(super) struct Arms {
    /// The mesh. Its skeleton is the part everybody has, for drawing.
    pub(super) model: Model,
    /// Only its hands, for the body seen from outside (gloves.rs).
    pub(super) hands: Option<Model>,
    /// The whole skeleton.
    pub(super) body: BodyOf<JOINTS>,
    /// Clips of the right arm, the left arm, and both when climbing. The first one also
    /// knows where the blade sits in the hand.
    right: ArmClips,
    left: ArmClips,
    climb: ArmClips,
}

/// Both arms as they are right now, and for left and right how much they hold on to
/// something in the world (0..1). Such a hand stays put when the eyes look around.
pub(super) struct Raised {
    pub(super) pose: ArmPose,
    pub(super) holds: [f32; 2],
    /// What that is (holds.rs).
    pub(super) grips: [[Option<crate::holds::Grip>; 2]; 2],
}

impl Arms {
    /// Read the four files. Nothing if one is missing, damaged or from another version:
    /// render.rs then shows the simple hands without fingers.
    pub(super) unsafe fn load() -> Option<Arms> {
        let bytes = assets::find("suit_arms.nac")?;
        let avatar = AvatarOf::<JOINTS>::read(&bytes).map_err(|e| eprintln!("suit_arms.nac: {e}")).ok()?;
        let clips = |name: &str, clips: &[&str]| {
            ArmClips::parse(&assets::find(name)?, clips).map_err(|e| eprintln!("{name}: {e}")).ok()
        };
        let (right, left, climb) =
            (clips("null_right.nac", &right::NAMES)?, clips("null_left.nac", &left::NAMES)?, clips("null_climb.nac", &climb::NAMES)?);
        let maps = upload_maps(&avatar, FIRST_MAP + 42);
        let vao = upload_mesh(&avatar.vertices, &avatar.indices);
        let hands = hero::gloves::faces(&avatar.vertices, &avatar.indices);
        let cut = (upload_mesh(&avatar.vertices, &hands), hands.len() as i32);
        let mut arms = Self::new(avatar, right, left, climb, vao, maps);
        let b = &arms.model.body;
        let body = Body { bind: b.bind, offset: b.offset, hip: b.hip, lift: b.lift };
        arms.hands = (cut.1 > 0).then_some(Model { vao: cut.0, count: cut.1, maps, clothes: hero::SUIT, lantern: None, body });
        Some(arms)
    }
    fn new(avatar: AvatarOf<JOINTS>, right: ArmClips, left: ArmClips, climb: ArmClips, vao: u32, maps: [u32; 2]) -> Arms {
        let AvatarOf { bind, offset, hip, lift, .. } = avatar;
        let everybody = Body { bind: std::array::from_fn(|i| bind[i]), offset: std::array::from_fn(|i| offset[i]), hip, lift };
        Arms {
            model: Model { vao, count: avatar.indices.len() as i32, maps, clothes: hero::SUIT, lantern: None, body: everybody },
            hands: None,
            body: BodyOf { bind, offset, hip, lift },
            right,
            left,
            climb,
        }
    }
    pub(super) fn parents(&self) -> &[usize; JOINTS] {
        &self.right.parents
    }
    /// The blade in the right hand's own frame.
    pub(super) fn grip(&self) -> Frame {
        self.right.grip
    }
    /// Where the eyes are on this skeleton.
    pub(super) fn head(&self) -> V {
        EYE * self.body.hip + Y * self.body.lift
    }
    /// The left and the right hand held up and open, for gestures made of code. No clip of
    /// the right hand is open, so it borrows the fingers of the left one, mirrored.
    pub(super) fn open(&self) -> [ArmPose; 2] {
        let left = self.left.clips[left::Play::Aim as usize].at(0.);
        let mut right = self.right.clips[right::Play::Choke as usize].at(0.);
        let (bind, up) = (&self.body.bind, self.parents());
        for (l, r) in arm_bones::<JOINTS>(LEFT, 4).zip(arm_bones::<JOINTS>(RIGHT, 4)) {
            // How far this joint has turned away from the unposed hand, left and right swapped.
            let [x, y, z, w] = bind[up[l]].turn.then(left.turn[l]).then(bind[l].turn.inverse()).0;
            right.turn[r] = bind[up[r]].turn.inverse().then(Quat([x, -y, -z, w])).then(bind[r].turn);
        }
        [left, right]
    }
    /// How much time the left arm has to keep the balance during a cut, 0..1.
    pub(super) fn spare(&self, g: &Game) -> f32 {
        Self::left_spare(g)
    }
    /// Everything the player's hands are doing, as one pose. +Z is the view direction.
    pub(super) fn pose(&self, g: &Game, trial: Option<f32>) -> Raised {
        let deeds = Deeds::of(g);
        let mut pose = self.right_arm(g, &deeds, 0.);
        pose.lay(&self.left_arm(g, &deeds), LEFT, 1.);
        let mut grips = [g.grips(0), g.grips(1)];
        // A shot cannot wait until the hand has let go properly.
        let busy = smooth(Arms::left_busy(g, &deeds));
        grips[0].iter_mut().flatten().for_each(|g| g.w *= 1. - busy);
        for (arm, held) in [(LEFT, &grips[0]), (RIGHT, &grips[1])] {
            self.close(&mut pose, held, arm);
        }
        let holds = Arms::holding(&grips);
        // A body over the shoulder: the left hand holds on to it, and FIRE throws it.
        let held = heft::holds(&g.poise) * (1. - holds[0]);
        if heft::weight(&g.poise).max(held) > 0.001 {
            let [left, right] = self.open();
            pose = heft::heft(&self.body, self.parents(), &pose, [&left, &right], self.head(), 0., held, &g.poise);
        }
        if let Some(t) = trial {
            pose.lay_fingers(&self.right.clips[right::Play::Wave as usize].seconds(t), RIGHT, 1.);
            pose.lay(&self.left.clips[left::Play::Wave as usize].seconds(t), LEFT, 1.);
        }
        Raised { pose, holds, grips }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// The arms without a graphics card, and the vertices of their mesh.
    pub(in super::super) fn arms() -> (Arms, Vec<Vertex>) {
        let bytes = assets::read("suit_arms.nac");
        let mut avatar = AvatarOf::<JOINTS>::read(&bytes).unwrap();
        assert!(avatar.chains.is_empty());
        let skin = std::mem::take(&mut avatar.vertices);
        let clips = |name: &str, clips: &[&str]| ArmClips::parse(&assets::read(name), clips).unwrap();
        let (right, left, climb) =
            (clips("null_right.nac", &right::NAMES), clips("null_left.nac", &left::NAMES), clips("null_climb.nac", &climb::NAMES));
        (Arms::new(avatar, right, left, climb, 0, [0; 2]), skin)
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn damaged_arms_are_rejected() {
        let file = assets::read("suit_arms.nac");
        assert!(AvatarOf::<JOINTS>::read(&file[..file.len() - 1]).is_err());
        // The body has fewer bones, and nobody else can use the arms.
        assert!(AvatarOf::<JOINTS>::read(&assets::read("suit.nac")).is_err());
        assert!(Avatar::read(&file).is_err());
        let clips = assets::read("null_left.nac");
        assert!(ArmClips::parse(&clips[..clips.len() - 1], &left::NAMES).is_err());
        assert!(ArmClips::parse(&clips, &right::NAMES).is_err());
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn every_hand_has_five_fingers_with_three_joints_and_skin_on_each() {
        let (arms, skin) = arms();
        let mut seen = std::collections::HashSet::new();
        for arm in [LEFT, RIGHT] {
            let own: Vec<usize> = arm_bones::<JOINTS>(arm, 0).collect();
            assert_eq!(own.len(), 4 + 15);
            let hand = arm + 3;
            for finger in fingers::<JOINTS>(arm) {
                assert_eq!(finger.len(), 3);
                let mut up = hand;
                for &b in *finger {
                    assert!(own.contains(&b) && seen.insert(b));
                    assert_eq!(arms.parents()[b], up);
                    let points = skin.iter().filter(|v| (0..4).any(|k| v.joints[k] as usize == b && v.weights[k] > 127)).count();
                    assert!(points > 9, "bone {b} moves {points} points");
                    up = b;
                }
            }
        }
        assert_eq!(seen.len(), 30);
        // All files agree about what hangs from what.
        for other in [&arms.left, &arms.climb] {
            assert_eq!(&other.parents, arms.parents());
        }
    }

    /// Finger tips of the borrowed right hand are where those of the left one are, on the
    /// other side.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn the_open_right_hand_mirrors_the_left_one() {
        let (arms, _) = arms();
        let open = arms.open();
        let reach = |pose: &ArmPose, arm: usize, side: f32| {
            let b = arms.body.bones(arms.parents(), pose);
            let hand = b[arm + 3].then(Frame { turn: arms.body.bind[arm + 3].turn.inverse(), at: O });
            fingers::<JOINTS>(arm).iter().map(|f| hand.turn.inverse().rotate(b[f[2]].at - hand.at)).map(|v| V(v.0 * side, v.1, v.2)).collect::<Vec<V>>()
        };
        for (l, r) in reach(&open[0], LEFT, 1.).into_iter().zip(reach(&open[1], RIGHT, -1.)) {
            assert!((l - r).len() < 0.004, "{l:?} {r:?}");
        }
    }

    /// The clips of one arm never decide anything about the other one.
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn laying_an_arm_leaves_the_other_alone() {
        let (arms, _) = arms();
        let (a, b) = (arms.right.clips[0].at(0.), arms.left.clips[left::Play::Guard as usize].at(0.));
        let mut p = a.clone();
        p.lay(&b, LEFT, 1.);
        for i in arm_bones::<JOINTS>(RIGHT, 0) {
            assert!(p.turn[i] == a.turn[i]);
        }
        for i in arm_bones::<JOINTS>(LEFT, 0) {
            assert!(p.turn[i].0.iter().zip(b.turn[i].0).map(|(a, b)| a * b).sum::<f32>().abs() > 0.9999);
        }
        let mut p = a.clone();
        p.lay_fingers(&b, LEFT, 1.);
        assert!(p.turn[LEFT + 1] == a.turn[LEFT + 1] && p.turn[LEFT + 3] == a.turn[LEFT + 3]);
    }
}
