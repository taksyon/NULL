//! Bends the player's arms and legs until hands and feet are on what is being climbed.
//!
//! holds.rs says where that is: this rung, that edge, in the world. The arms in front of
//! the camera and the body seen from outside have different skeletons, but the same
//! code serves both: put the hand around the thing, then find the elbow that fits
//! between hand and shoulder. No clip has to know how far apart the rungs are, and
//! nothing slides.
use super::*;
use crate::holds::{Grip, Shape};

/// Where the middle of the thing lies in the hand: metres from the wrist towards the
/// knuckles, and out of the palm. tools/arm_climb.py prints these numbers.
fn seat(s: Shape) -> (f32, f32) {
    match s {
        Shape::Rung => (0.084, 0.0424),
        Shape::Pipe => (0.080, 0.0880),
        Shape::Chain => (0.080, 0.0538),
        Shape::Edge => (0.108, 0.0220),
        // Not in the hand but under the heel of it.
        Shape::Flat => (0.030, 0.0285),
    }
}

/// The turn of a hand whose knuckles point along `fingers`, with the thumb at `thumb`.
fn turn_of(fingers: V, thumb: V) -> Quat {
    let x = fingers.unit();
    let y = (thumb - x * x.dot(thumb)).unit();
    Quat::from_axes([x, y, armor::cross(x, y)])
}

/// Where the wrist of a hand has to be, and how the hand is turned, to hold something.
pub(super) fn wrist<const N: usize>(bind: &[Frame; N], arm: usize, g: &Grip) -> Frame {
    let (hand, index, middle) = (bind[arm + 3], bind[arm + 6].at, bind[arm + 8].at);
    let turn = turn_of(g.fingers, g.thumb);
    let [x, _, z] = turn.axes();
    let palm = z * if arm == LEFT { 1. } else { -1. };
    let ((a, b), (c, d)) = (seat(g.shape.0), seat(g.shape.1));
    let (along, out) = (a + (c - a) * g.shape.2, b + (d - b) * g.shape.2);
    let was = turn_of(middle - hand.at, index - middle);
    Frame { turn: turn.then(was.inverse()).then(hand.turn), at: g.at - x * along - palm * out }
}

/// Move one arm of a posed skeleton to what it holds. `world` is where the skeleton is.
/// The shoulder follows by up to `give` metres if the arm is too short.
pub(super) fn hang<const N: usize>(grips: &[Option<Grip>], world: Frame, bind: &[Frame; N], bones: &mut [Frame; N], arm: usize, give: f32) {
    let (upper, elbow, hand) = (arm + 1, arm + 2, arm + 3);
    let was = bones[hand];
    let mut goal = world.then(was);
    // The elbow goes on pointing where it did, as far as the hand is still free.
    let line = (was.at - bones[upper].at).unit();
    let bent = bones[elbow].at - bones[upper].at;
    let mut pole = world.turn.rotate((bent - line * bent.dot(line)).unit());
    let mut most = 0f32;
    for g in grips.iter().flatten() {
        goal = goal.mix(wrist(bind, arm, g), g.w);
        pole = pole.mix(g.elbow.unit(), g.w);
        most = most.max(g.w);
    }
    if most <= 0. {
        return;
    }
    let home = world.inverse();
    let (goal, pole) = (home.then(goal), home.turn.rotate(pole));
    let far = goal.at - bones[upper].at;
    let long = (bones[elbow].at - bones[upper].at).len() + (was.at - bones[elbow].at).len();
    let short = far.unit() * (far.len() - long * 0.975).clamp(0., give);
    for bone in &mut bones[upper..hand] {
        bone.at = bone.at + short;
    }
    let mut reach = *bones;
    reach[hand].at = was.at + short;
    bend(&mut reach, upper, goal.at, pole);
    // The forearm turns with the hand, most of the way. A wrist cannot do it alone.
    let easy = reach[elbow].turn.then(bind[elbow].turn.inverse()).then(bind[hand].turn);
    let change = goal.turn.then(easy.inverse());
    let bone = (reach[hand].at - reach[elbow].at).unit();
    let twist = 2. * V(change.0[0], change.0[1], change.0[2]).dot(bone).atan2(change.0[3]);
    reach[elbow].turn = Quat::about(bone, poise::wrap(twist) * 0.7 * most).then(reach[elbow].turn);
    let now = Frame { turn: goal.turn, at: reach[hand].at };
    let change = now.then(was.inverse());
    for i in arm_bones::<N>(arm, 3) {
        reach[i] = change.then(bones[i]);
    }
    *bones = reach;
}

impl Hero {
    /// Put both feet on whatever they stand on while climbing.
    fn tread(&self, g: &Game, world: Frame, bones: &mut [Frame; BONES]) {
        let bind = &self.body.body.bind;
        let home = world.inverse();
        for (foot, leg) in [Bone::L_LEG, Bone::R_LEG].into_iter().enumerate() {
            let Some(t) = g.tread(foot).filter(|t| t.w > 0.) else { continue };
            let (ankle, toe) = (bind[leg + 2], bind[leg + 3]);
            let ball = V((toe.at.0 - ankle.at.0) * 0.6, -ankle.at.1, (toe.at.2 - ankle.at.2) * 0.9);
            let toes = home.turn.rotate(t.toes);
            let turn = Quat::yaw(toes.0.atan2(toes.2)).then(Quat::about(X, t.heel));
            let at = home.then(Frame { turn: Quat::NONE, at: t.at }).at - turn.rotate(ball);
            let was = [bones[leg + 2], bones[leg + 3]];
            let goal = was[0].at.mix(at, t.w);
            bend(bones, leg, goal, home.turn.rotate(t.knee));
            bones[leg + 2].turn = was[0].turn.mix(turn.then(ankle.turn), t.w);
            let step = bones[leg + 2].turn.then(ankle.turn.inverse());
            bones[leg + 3].at = bones[leg + 2].at + step.rotate(toe.at - ankle.at);
            bones[leg + 3].turn = was[1].turn.mix(step.then(toe.turn), t.w);
        }
    }

    /// The body seen from outside while it climbs: hands and feet to their places.
    pub(super) fn cling(&self, g: &Game, world: Frame, bones: &mut [Frame; BONES]) {
        for (hand, arm) in [LEFT, RIGHT].into_iter().enumerate() {
            hang(&g.grips(hand), world, &self.body.body.bind, bones, arm, 0.05);
        }
        self.tread(g, world, bones);
    }
    /// Its fingers, which are only three: closed around a rung, long on a ledge.
    pub(super) fn clench(&self, g: &Game, pose: &mut Pose) {
        let fist = self.clip(Play::Armed).at(0.);
        let open = self.clip(Play::Cast).seconds(0.2);
        for (hand, arm) in [LEFT, RIGHT].into_iter().enumerate() {
            for grip in g.grips(hand).iter().flatten() {
                let tight = |s: Shape| match s {
                    Shape::Rung => 0.95,
                    Shape::Chain => 0.85,
                    Shape::Pipe => 0.6,
                    Shape::Edge => 0.45,
                    Shape::Flat => 0.,
                };
                let (a, b, t) = grip.shape;
                let mut fingers = open.clone();
                fingers.lay_fingers(&fist, arm, (tight(a) + (tight(b) - tight(a)) * t) * (1. - grip.open[2]));
                pose.lay_fingers(&fingers, arm, grip.w);
            }
        }
    }

    /// How the trunk hangs on a pipe or a ladder. The limbs come later, see `cling`.
    pub(super) fn hanging(&self, g: &Game) -> Pose {
        let clip = self.clip(Play::Climb);
        let c = &g.climber;
        let mut pose = clip.at(0.15 * (clip.frames.len() - 1) as f32);
        let bones = &self.clips.parents;
        if g.climber.line.is_some() {
            // Dangling: both legs back and a little apart, slower than the ropes hum.
            let swing = (g.poise.clock * 3.1).sin() * 0.10;
            for (leg, k) in [(Bone::L_LEG, 1.), (Bone::R_LEG, -1.)] {
                pose.bend(bones, leg, Quat::about(X, 0.22 + swing * k));
                pose.bend(bones, leg + 1, Quat::about(X, 0.45 + 0.15 * k));
            }
            return pose;
        }
        // The hips stay away from the wall and swing under the arm that carries.
        pose.root = pose.root + V(-0.035 * c.sway, -0.045 + 0.02 * g.pull(), -0.10);
        pose.bend(bones, 0, Quat::about(Z, -0.05 * c.sway));
        pose.bend(bones, Bone::SPINE1, Quat::about(Z, 0.11 * c.sway).then(Quat::about(X, 0.05)));
        pose.bend(bones, Bone::CHEST, Quat::yaw(0.10 * c.sway));
        pose.bend(bones, Bone::HEAD, Quat::about(Z, -0.05 * c.sway));
        pose
    }
}
