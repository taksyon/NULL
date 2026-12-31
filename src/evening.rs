//! What the director does in his own rooms: he writes, leans back and rubs his eyes, takes a book
//! from the shelf and reads in it, pours himself a drink, stands at the window.
//!
//! The recordings of habits.nac know sitting and standing, but nobody in them has a desk or a
//! glass. So the body comes from there, and this file says where the hands are, second by second,
//! how the back bends and what he holds. Every act is a list of moments, and between two of them
//! everything glides. It follows from the seconds spent in the act and from nothing else, like
//! habit.rs: there is nothing to save, and no rule asks for it.
//!
//! Places are metres from the soles, X to his left, Y up, Z ahead.
use super::*;

/// Where a hand is at one moment.
#[derive(Clone, Copy)]
struct Grip {
    time: f32,
    /// How much this file decides about the arm, 0..1. The rest is the recording.
    much: f32,
    /// The wrist, measured from the soles, or from the base of the skull if `face`.
    at: V,
    face: bool,
    /// Which way the fingers point, and the thumb.
    fingers: V,
    thumb: V,
    /// How far the fingers are closed, 0..1.
    fist: f32,
}
const fn grip(time: f32, much: f32, at: V, fingers: V, thumb: V, fist: f32) -> Grip {
    Grip { time, much, at, face: false, fingers, thumb, fist }
}
const fn at_face(time: f32, at: V, fingers: V, thumb: V, fist: f32) -> Grip {
    Grip { time, much: 1., at, face: true, fingers, thumb, fist }
}

/// The things he holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Prop {
    /// One half of a book: a cover with pages on it.
    Half,
    Bottle,
    Glass,
    /// What is in the glass.
    Drink,
    Pen,
}
pub(super) const PROPS: [Prop; 5] = [Prop::Half, Prop::Bottle, Prop::Glass, Prop::Drink, Prop::Pen];

const WRITE: f32 = 38.;

// A hand that lies on paper, one that holds a pen, one below a book, one around a glass.
const PEN: (V, V) = (V(0.42, -0.42, 0.80), V(0.62, 0.72, 0.05));
const FLAT: (V, V) = (V(-0.45, -0.12, 0.88), V(-0.90, 0.10, -0.42));
const BELOW: (V, V) = (V(-0.10, 0.50, 0.86), V(1., 0.05, 0.10));
const AROUND: (V, V) = (V(-0.35, 0., 0.94), V(0., 1., 0.));

/// Right hand and left hand of each act.
fn hands(act: Act) -> [&'static [Grip]; 2] {
    const PAPER: V = V(-0.060, 0.835, 0.450);
    const LAP: V = V(-0.14, 0.62, 0.30);
    const BRIDGE: V = V(-0.075, -0.045, 0.165);
    const UP: (V, V) = (V(0.42, 0.88, -0.22), V(-0.75, 0.25, -0.60));
    const WRITE_R: [Grip; 9] = [
        grip(0., 1., PAPER, PEN.0, PEN.1, 0.75),
        grip(13., 1., PAPER, PEN.0, PEN.1, 0.75),
        grip(14.2, 1., V(-0.31, 0.85, 0.43), PEN.0, V(0.75, 0.62, 0.05), 0.65),
        grip(18., 1., V(-0.31, 0.85, 0.43), PEN.0, V(0.75, 0.62, 0.05), 0.65),
        grip(19.6, 0.5, LAP, PEN.0, PEN.1, 0.35),
        at_face(21.2, BRIDGE, UP.0, UP.1, 0.45),
        at_face(24.6, BRIDGE, UP.0, UP.1, 0.45),
        grip(26.4, 0., LAP, PEN.0, PEN.1, 0.3),
        grip(33., 0., LAP, PEN.0, PEN.1, 0.3),
    ];
    const WRITE_L: [Grip; 4] = [
        grip(0., 1., V(0.19, 0.795, 0.45), FLAT.0, FLAT.1, 0.12),
        grip(18., 1., V(0.19, 0.795, 0.45), FLAT.0, FLAT.1, 0.12),
        grip(20., 0., V(0.16, 0.70, 0.36), FLAT.0, FLAT.1, 0.25),
        grip(33., 0., V(0.16, 0.70, 0.36), FLAT.0, FLAT.1, 0.25),
    ];
    // Under the end of the book that lies on the row in front of him.
    const SHELF: V = V(0.05, 1.385, 0.47);
    const READ: V = V(0.045, 1.13, 0.255);
    const EDGE: V = V(-0.215, 1.10, 0.25);
    const SIDE: (V, V) = (V(0.32, 0.45, 0.84), V(-0.95, 0.10, 0.28));
    const BROWSE_L: [Grip; 8] = [
        grip(0., 0., V(0.2, 0.95, 0.2), BELOW.0, BELOW.1, 0.2),
        grip(0.5, 0., V(0.2, 0.95, 0.2), BELOW.0, BELOW.1, 0.2),
        grip(1.9, 1., SHELF, BELOW.0, BELOW.1, 0.15),
        grip(2.3, 1., SHELF, BELOW.0, BELOW.1, 0.32),
        grip(3.7, 1., READ, BELOW.0, BELOW.1, 0.25),
        grip(11.2, 1., READ, BELOW.0, BELOW.1, 0.25),
        grip(12.6, 1., SHELF, BELOW.0, BELOW.1, 0.32),
        grip(14.2, 0., V(0.2, 0.95, 0.2), BELOW.0, BELOW.1, 0.2),
    ];
    const BROWSE_R: [Grip; 9] = [
        grip(0., 0., V(-0.2, 0.95, 0.15), SIDE.0, SIDE.1, 0.2),
        grip(2.6, 0., V(-0.2, 0.95, 0.15), SIDE.0, SIDE.1, 0.2),
        grip(4.0, 1., EDGE, SIDE.0, SIDE.1, 0.3),
        grip(6.9, 1., EDGE, SIDE.0, SIDE.1, 0.3),
        // Turns a page.
        grip(7.4, 1., V(-0.16, 1.22, 0.24), V(0.55, 0.25, 0.80), V(0., 0.9, -0.3), 0.35),
        grip(8.0, 1., V(-0.02, 1.24, 0.22), V(0.55, 0.10, 0.82), V(0.2, 0.9, -0.3), 0.3),
        grip(8.9, 1., EDGE, SIDE.0, SIDE.1, 0.3),
        grip(10.8, 1., EDGE, SIDE.0, SIDE.1, 0.3),
        grip(12.2, 0., V(-0.2, 0.95, 0.15), SIDE.0, SIDE.1, 0.2),
    ];
    const HOLD: (V, V) = (V(0.30, 0., 0.95), V(0., 1., 0.));
    const POUR_R: [Grip; 9] = [
        grip(0., 0., V(-0.2, 0.95, 0.15), HOLD.0, HOLD.1, 0.2),
        grip(0.4, 0., V(-0.2, 0.95, 0.15), HOLD.0, HOLD.1, 0.1),
        grip(1.6, 1., BOTTLE, HOLD.0, HOLD.1, 0.25),
        grip(2.0, 1., BOTTLE, HOLD.0, HOLD.1, 0.6),
        grip(3.3, 1., V(-0.14, 1.27, 0.27), V(0.35, 0.40, 0.85), V(0.86, -0.42, 0.05), 0.6),
        grip(4.9, 1., V(-0.14, 1.285, 0.27), V(0.35, 0.40, 0.85), V(0.80, -0.56, 0.05), 0.6),
        grip(6.4, 1., BOTTLE, HOLD.0, HOLD.1, 0.6),
        grip(6.8, 1., BOTTLE, HOLD.0, HOLD.1, 0.25),
        grip(8.2, 0., V(-0.2, 0.95, 0.15), HOLD.0, HOLD.1, 0.2),
    ];
    const SIP: V = V(0.095, 0.022, 0.165);
    const CHEST: V = V(0.17, 1.15, 0.27);
    const POUR_L: [Grip; 12] = [
        grip(0., 0., V(0.2, 0.95, 0.15), AROUND.0, AROUND.1, 0.2),
        grip(0.7, 0., V(0.2, 0.95, 0.15), AROUND.0, AROUND.1, 0.1),
        grip(1.9, 1., GLASS, AROUND.0, AROUND.1, 0.25),
        grip(2.2, 1., GLASS, AROUND.0, AROUND.1, 0.5),
        grip(3.3, 1., V(0.13, 1.08, 0.30), AROUND.0, AROUND.1, 0.5),
        grip(7.6, 1., CHEST, AROUND.0, AROUND.1, 0.5),
        at_face(8.9, SIP, V(-0.98, 0.05, 0.10), V(0., 0.72, -0.70), 0.5),
        at_face(9.9, SIP, V(-0.98, 0.05, 0.10), V(0., 0.66, -0.75), 0.5),
        grip(11.3, 1., CHEST, AROUND.0, AROUND.1, 0.5),
        grip(13.6, 1., CHEST, AROUND.0, AROUND.1, 0.5),
        grip(15.0, 1., GLASS, AROUND.0, AROUND.1, 0.3),
        grip(16.4, 0., V(0.2, 0.95, 0.15), AROUND.0, AROUND.1, 0.2),
    ];
    const BACK_R: [Grip; 2] = [
        grip(0., 0., V(-0.20, 0.92, -0.05), V(0.6, -0.7, -0.2), V(0.3, 0.3, -0.9), 0.3),
        grip(1.6, 1., V(-0.085, 0.985, -0.185), V(0.90, -0.42, 0.), V(0.35, 0.90, -0.1), 0.45),
    ];
    const BACK_L: [Grip; 2] = [
        grip(0., 0., V(0.20, 0.92, -0.05), V(-0.6, -0.7, -0.2), V(-0.3, 0.3, -0.9), 0.3),
        grip(1.4, 1., V(0.095, 0.965, -0.150), V(-0.90, -0.42, 0.), V(-0.35, 0.90, -0.1), 0.35),
    ];
    match act {
        Act::Write => [&WRITE_R, &WRITE_L],
        Act::Browse => [&BROWSE_R, &BROWSE_L],
        Act::Pour => [&POUR_R, &POUR_L],
        Act::Gaze => [&BACK_R, &BACK_L],
        _ => [&[], &[]],
    }
}
/// Where bottle and glass stand on the kitchen island: the wrist of whoever takes them.
const BOTTLE: V = V(-0.17, 1.03, 0.445);
const GLASS: V = V(0.16, 0.975, 0.435);
/// The height of the island, and how far the middle of each is above what it stands on.
const TOP: f32 = 0.92;
const FOOT: [f32; 2] = [0.105, 0.045];
/// The moments at which they are in a hand.
const BOTTLE_HELD: (f32, f32) = (1.85, 6.55);
const GLASS_HELD: (f32, f32) = (2.05, 14.9);
/// The closed book: from the back to the open side, from end to end, and how thick.
const BOOK: (f32, f32, f32) = (0.150, 0.216, 0.033);
/// The book has left its row between these two.
const BOOK_HELD: (f32, f32) = (2.0, 12.5);
/// The pen is on the desk from the first to the second, while he leans back.
const PEN_DOWN: f32 = 18.35;
const PEN_UP: f32 = 35.6;
/// Seconds in which a thing leaves its place for the hand, or the hand for the place.
const TAKE: f32 = 0.35;
/// Where the pen is put down, beside the paper: the fourth moment of the right hand.
const BESIDE: usize = 3;

/// How far the back leans forwards, and the head hangs down and turns to the left, in degrees.
fn carriage(act: Act, t: f32) -> V {
    let track = |keys: &[(f32, f32)]| {
        let k = keys.iter().rposition(|k| k.0 <= t).unwrap_or(0);
        let (a, b) = (keys[k], keys[(k + 1).min(keys.len() - 1)]);
        if b.0 > a.0 { a.1 + (b.1 - a.1) * smooth((t - a.0) / (b.0 - a.0)) } else { a.1 }
    };
    match act {
        Act::Write => V(
            track(&[(0., 22.), (13., 22.), (14.5, 18.), (18., 18.), (20., -5.), (33., -5.), (36., 22.)]),
            track(&[(0., 17.), (13., 17.), (14.5, 15.), (18., 15.), (20., 0.), (21.2, 13.), (24.6, 13.), (26.5, -9.), (30., -9.), (33., 0.), (36., 17.)]),
            // Along the lines while he reads, and then to nothing in particular.
            track(&[(14., 0.), (14.8, 9.), (15.6, -5.), (15.9, 9.), (16.7, -5.), (17., 8.), (18., -3.), (26., 0.), (28., 24.), (31.5, 24.), (33.5, 0.)]),
        ),
        Act::Browse => V(
            track(&[(0., 0.), (1.9, 7.), (3.7, 5.), (11., 5.), (12.6, 7.), (14., 0.)]),
            track(&[(0., -8.), (0.8, -8.), (2.2, 6.), (3.7, 25.), (11.2, 25.), (12.4, 2.), (14., 0.)]),
            track(&[(0., -20.), (1., 12.), (2., 3.), (4.4, 8.), (6.8, -9.), (8.2, 9.), (11., -8.), (12.4, 3.), (14., 0.)]),
        ),
        Act::Pour => V(
            track(&[(0., 0.), (1.8, 23.), (2.1, 23.), (3.3, 3.), (5., 4.), (6.3, 21.), (6.7, 21.), (7.8, 0.), (8.9, -3.), (9.9, -4.), (11.3, 0.), (13.4, 0.), (14.8, 23.), (15.1, 23.), (16.4, 0.)]),
            track(&[(0., 8.), (1.8, 20.), (5., 22.), (6.6, 18.), (7.6, 2.), (8.9, -4.), (9.9, -14.), (11.3, 3.), (12., 0.), (15., 18.), (16., 0.)]),
            track(&[(0., 0.), (6., -4.), (6.6, 0.), (11.3, 0.), (12.2, 22.), (13.4, 22.), (14.4, 0.)]),
        ),
        // At the window: the city from one end to the other.
        Act::Gaze => V(-3., 3. + 3. * (t * 0.23).sin(), 16. * (t * 0.31).sin() + 5. * (t * 0.83).sin()) * smooth(t / 1.8),
        _ => O,
    }
}

/// A hand between two moments. The numbers of its fingers and thumb are blended as they are.
fn now(keys: &[Grip], t: f32, skull: V) -> Option<Grip> {
    let place = |g: Grip| Grip { at: if g.face { skull + g.at } else { g.at }, face: false, ..g };
    let k = keys.iter().rposition(|k| k.time <= t)?;
    let a = place(keys[k]);
    let Some(&b) = keys.get(k + 1) else { return Some(a) };
    let b = place(b);
    let s = smooth((t - a.time) / (b.time - a.time));
    let mix = |x: f32, y: f32| x + (y - x) * s;
    // What comes from the recording has no place of its own: it leaves for the next one.
    let at = if a.much <= 0. { b.at } else if b.much <= 0. { a.at } else { a.at.mix(b.at, s) };
    Some(Grip {
        much: mix(a.much, b.much),
        at,
        fingers: a.fingers.mix(b.fingers, s),
        thumb: a.thumb.mix(b.thumb, s),
        fist: mix(a.fist, b.fist),
        ..a
    })
}
/// The clock of an act. Writing goes round and round, the others happen once.
fn clock(act: Act, time: f32) -> f32 {
    if act == Act::Write { time.max(0.) % WRITE } else { time.max(0.) }
}
/// The hand while it writes: along the line, back, and the next one a little lower.
fn strokes(t: f32) -> V {
    let going = smooth(t / 0.6) * smooth((13. - t) / 0.4);
    let line = t / 3.1;
    let along = (line.fract() / 0.88).min(1.) - smooth((line.fract() - 0.88) / 0.12);
    let small = V((t * 19.).sin() * 0.0025, (t * 7.3).sin().max(0.) * 0.002, (t * 23.).sin() * 0.004 + (t * 11.).sin() * 0.002);
    (V(0.045 - 0.10 * along, 0., 0.03 - 0.011 * line.floor()) + small) * going
}

/// The hands of one act, right and left.
fn both(act: Act, time: f32, skull: V) -> [Option<Grip>; 2] {
    let t = clock(act, time);
    let [mut right, mut left] = hands(act).map(|keys| now(keys, t, skull));
    if act == Act::Write {
        if t > 33. {
            // Back to the pen, which lies where he put it down, and with it to the paper.
            let keys = hands(act);
            let (pen, begin) = (keys[0][BESIDE], keys.map(|k| k[0]));
            let s = smooth((t - 33.) / (PEN_UP - 33.));
            let on = smooth((t - PEN_UP - TAKE) / 1.3);
            let hand = Grip { much: s, at: pen.at.mix(begin[0].at, on), thumb: pen.thumb.mix(begin[0].thumb, on), fist: pen.fist + (begin[0].fist - pen.fist) * on, ..begin[0] };
            (right, left) = (Some(hand), Some(Grip { much: s, ..begin[1] }));
        }
        if let Some(r) = &mut right {
            r.at = r.at + strokes(t);
        }
    }
    [right, left]
}
/// The acts that this file has something to say about, with their shares: the one that ends and
/// the one that has begun.
fn acts(m: &Motion) -> [(Act, f32, f32); 2] {
    let s = smooth(m.blend);
    let awake = if m.limp.is_some() || m.dying.is_some() { 0. } else { 1. };
    // One and the same act twice would lift the hands in between.
    [(m.last, m.last_time, (1. - s) * awake), (m.act, m.time, s * awake)]
}

/// Back, head and fingers, while the body is still a list of angles.
pub(super) fn before(lib: &Library, pose: &mut Pose, m: &Motion) {
    for (act, time, share) in acts(m) {
        if share <= 0. || !act.absorbing() {
            continue;
        }
        let k = std::f32::consts::PI / 180. * share;
        let c = carriage(act, clock(act, time)) * k;
        let p = &lib.parents;
        // Not the lowest bone of the spine: the legs hang from it.
        for bone in [Bone::SPINE1, Bone::CHEST] {
            pose.bend(p, bone, Quat::about(X, c.0 * 0.5));
        }
        for (bone, part) in [(Bone::NECK, 0.4), (Bone::HEAD, 0.6)] {
            pose.bend(p, bone, Quat::yaw(c.2 * part).then(Quat::about(X, c.1 * part)));
        }
        let fist = &lib.clips[CARRY].frames[0];
        let open = &lib.clips[IDLE].frames[0];
        for (grip, from) in both(act, time, O).into_iter().zip([Bone::R_HAND + 1, Bone::L_ARM + 4]) {
            let Some(g) = grip else { continue };
            // The right fist of those who carry, for either hand, since the left one lies on a barrel.
            let to = if from == Bone::L_ARM + 4 { Bone::R_ARM } else { Bone::L_LEG };
            for i in from..to {
                pose.turn[i] = pose.turn[i].mix(open.turn[i].mix(fist.turn[i], g.fist), g.much * share);
            }
        }
    }
}

impl super::Body {
    /// The arms, once the joints are known.
    pub(super) fn chores(&self, bones: &mut [Frame; BONES], m: &Motion) {
        let skull = bones[Bone::HEAD].at;
        for (act, time, share) in acts(m) {
            if share <= 0. || !act.absorbing() {
                continue;
            }
            for ((grip, arm), x) in both(act, time, skull).into_iter().zip([Bone::R_ARM, Bone::L_ARM]).zip([-1., 1.]) {
                let Some(g) = grip else { continue };
                let goal = Frame { turn: bearing::palm(self, arm, g.fingers, g.thumb), at: g.at };
                let goal = bones[arm + 3].mix(goal, g.much * share);
                let out = if act == Act::Gaze { V(x, -0.15, -0.55) } else { V(x * 0.75, -1., -0.30) };
                self.put_arm(bones, arm, goal, out);
            }
        }
    }
    /// The middle of a palm of the unposed body: X towards the thumb, Y along the fingers, Z out
    /// of the palm.
    fn hollow(&self, arm: usize) -> Frame {
        let at = |k: usize| self.bind[arm + k].at;
        let along = (at(8) - at(3)).unit();
        let thumb = at(6) - at(8);
        let thumb = (thumb - along * thumb.dot(along)).unit();
        let out = if arm == Bone::L_ARM { cross(along, thumb) } else { cross(thumb, along) };
        // Right hands have their thumb on the other side, so there Z would point into the back.
        let out = out.unit();
        Frame { turn: Quat::from_axes([cross(along, out), along, out]), at: at(3) + (at(8) - at(3)) * 0.88 + out * 0.018 }
    }
    /// Where bottle and glass stand on the kitchen island while nobody holds them: exactly where
    /// his hands let go of them. `floor` is the height he stands at, and `pose` bends the body
    /// for a moment of the act.
    pub(super) fn table(&self, floor: f32, pose: impl Fn(&Motion) -> Palette) -> Vec<(Prop, Rows)> {
        let at = |time: f32, prop: Prop| {
            let m = Motion { act: Act::Pour, last: Act::Pour, time, last_time: time, blend: 1., ..Motion::default() };
            self.holds(&m, &pose(&m), &[]).into_iter().find(|h| h.0 == prop)
        };
        let ends = [(BOTTLE_HELD.1, Prop::Bottle), (GLASS_HELD.1, Prop::Glass)];
        let mut all: Vec<_> = ends.into_iter().filter_map(|(t, prop)| at(t - 0.01, prop)).collect();
        for (prop, rows) in &mut all {
            // A hand is never quite level. What stands on a table is.
            let (x, z) = (rows[0][3], rows[2][3]);
            let y = floor + TOP + FOOT[(*prop == Prop::Glass) as usize];
            *rows = [[1., 0., 0., x], [0., 1., 0., y], [0., 0., 1., z]];
        }
        all
    }
    /// Where the book is in the shelf and the pen lies on the desk while nobody holds them: again
    /// where his hand lets go. `act` is Browse or Write, `pose` bends the body as he is there,
    /// looking towards `face`. `desk` is how high the top of the desk is in the world. `lie` says
    /// where the middle of a book of this width, thickness and length comes to lie on the row
    /// of books in front of a place: his is the one that is not upright among the others.
    pub(super) fn rests(&self, act: Act, face: V, desk: f32, lie: impl Fn(V, f32, f32, f32) -> Option<V>, pose: impl Fn(&Motion) -> Palette) -> Vec<(Prop, Rows)> {
        let time = if act == Act::Write { PEN_DOWN - TAKE } else { BOOK_HELD.1 - 0.01 };
        let m = Motion { act, last: act, time, last_time: time, blend: 1., ..Motion::default() };
        let mut all = self.holds(&m, &pose(&m), &[]);
        if let [(Prop::Half, lower), (Prop::Half, upper)] = &mut all[..] {
            let hand = V(lower[0][3], lower[1][3], lower[2][3]);
            // Flat, the long side into the shelf, and the back to the same side as in his hand.
            let (along, up) = (face.flat().unit(), Y);
            let across = cross(along, up);
            if let Some(middle) = lie(hand, BOOK.0, BOOK.2, BOOK.1) {
                let from = middle - across * (BOOK.0 * 0.5) - up * (BOOK.2 * 0.5 - 0.002);
                for (rows, turn, from) in [(lower, 1., from), (upper, -1., from + up * 0.029)] {
                    for (r, row) in rows.iter_mut().enumerate() {
                        let part = |v: V| [v.0, v.1, v.2][r];
                        *row = [part(across), part(along) * turn, part(up) * turn, part(from)];
                    }
                }
            }
        }
        for (_, rows) in all.iter_mut().filter(|h| h.0 == Prop::Pen) {
            // It lies flat, and points where it pointed in the hand.
            let along = V(rows[0][1], 0., rows[2][1]).unit();
            let across = cross(along, Y);
            for (r, row) in rows.iter_mut().enumerate() {
                let part = |v: V| [v.0, v.1, v.2][r];
                *row = [part(across), part(along), part(Y), row[3]];
            }
            rows[1][3] = desk + 0.0055;
        }
        all
    }
    /// What he holds: which thing, and three rows that take it to its place in the world.
    /// `palette` is the posed body. `table` is where bottle and glass come from and go to:
    /// he never stands on the same millimetre twice, so they slide that bit into his hand.
    pub(super) fn holds(&self, m: &Motion, palette: &Palette, table: &[(Prop, Rows)]) -> Vec<(Prop, Rows)> {
        let mut all = Vec::new();
        if m.blend < 0.5 || m.limp.is_some() || m.dying.is_some() {
            return all;
        }
        let t = clock(m.act, m.time);
        let mut hold = |prop: Prop, arm: usize, f: Frame, size: V| {
            // Place it on the unposed hand, then go where the hand has gone.
            let hand = arm + 3;
            let f = self.hollow(arm).then(f);
            let axes = f.turn.axes();
            let axes = [axes[0] * size.0, axes[1] * size.1, axes[2] * size.2];
            let mut rows = [[0.; 4]; 3];
            for (r, row) in rows.iter_mut().enumerate() {
                let p = palette[hand * 3 + r];
                let turn = |v: V| p[0] * v.0 + p[1] * v.1 + p[2] * v.2;
                *row = [turn(axes[0]), turn(axes[1]), turn(axes[2]), turn(f.at) + p[3]];
            }
            all.push((prop, rows));
        };
        // X of `hollow` points away from the thumb of the left hand and towards that of the right.
        let whole = V(1., 1., 1.);
        let upright = |x: f32| Frame { turn: Quat::about(Z, x * std::f32::consts::FRAC_PI_2), at: O };
        match m.act {
            Act::Write if t < PEN_DOWN || t > PEN_UP => {
                let turn = Quat::arc(Y, V(0.50, -0.60, -0.45).unit());
                hold(Prop::Pen, Bone::R_ARM, Frame { turn, at: V(0.045, 0.030, 0.030) }, whole);
            }
            Act::Browse if (BOOK_HELD.0..BOOK_HELD.1).contains(&t) => {
                // It slides out of the row and back into it.
                let out = 0.11 * (1. - smooth((t - BOOK_HELD.0) / 0.5) + smooth((t - BOOK_HELD.1 + 0.5) / 0.5));
                let open = smooth((t - 3.) / 0.9) * (1. - smooth((t - 10.6) / 0.9));
                let at = V(0., 0.02 + out, 0.004);
                let tilt = 0.16 * open;
                // Closed, both halves are on the same side with their pages on each other.
                hold(Prop::Half, Bone::L_ARM, Frame { turn: Quat::about(Y, -tilt), at }, whole);
                let turn = Quat::about(Y, std::f32::consts::PI * (1. - open) + tilt);
                let hinge = Z * 0.0145;
                let over = Frame { turn: turn.then(Quat::about(Z, std::f32::consts::PI)), at: at + (hinge - turn.rotate(hinge)) * (1. - open) };
                hold(Prop::Half, Bone::L_ARM, over, whole);
            }
            Act::Pour => {
                if (BOTTLE_HELD.0..BOTTLE_HELD.1).contains(&t) {
                    hold(Prop::Bottle, Bone::R_ARM, upright(-1.).then(Frame { turn: Quat::NONE, at: V(0., 0., 0.034) }), whole);
                }
                if (GLASS_HELD.0..GLASS_HELD.1).contains(&t) {
                    let f = upright(1.).then(Frame { turn: Quat::NONE, at: V(0., -0.01, 0.036) });
                    hold(Prop::Glass, Bone::L_ARM, f, whole);
                    // Not much, and he drinks all of it: the glass he puts back is empty.
                    let full = 0.7 * smooth((t - 3.5) / 1.6) * (1. - smooth((t - 8.9) / 1.1));
                    if full > 0.02 {
                        hold(Prop::Drink, Bone::L_ARM, f, V(1., full, 1.));
                    }
                }
            }
            _ => {}
        }
        let between = |(from, to): (f32, f32)| smooth((t - from) / TAKE) * smooth((to - t) / TAKE);
        // The two halves of the book are the same thing twice, each with a place of its own.
        let mut nth = [0; PROPS.len()];
        for (prop, rows) in &mut all {
            let s = match prop {
                Prop::Bottle => between(BOTTLE_HELD),
                Prop::Glass => between(GLASS_HELD),
                Prop::Half => between(BOOK_HELD),
                Prop::Pen => smooth((PEN_DOWN - t) / TAKE).max(smooth((t - PEN_UP) / TAKE)),
                Prop::Drink => continue,
            };
            let which = nth[*prop as usize];
            nth[*prop as usize] += 1;
            let Some((_, stand)) = table.iter().filter(|s| s.0 == *prop).nth(which) else { continue };
            let long = |rows: &Rows, k: usize| V(rows[0][k], rows[1][k], rows[2][k]).len();
            let size: [f32; 3] = std::array::from_fn(|k| long(stand, k) + (long(rows, k) - long(stand, k)) * s);
            for (row, still) in rows.iter_mut().zip(stand) {
                for (x, y) in row.iter_mut().zip(still) {
                    *x = y + (*x - y) * s;
                }
            }
            // A pen that turns from lying to written with must not get shorter on the way.
            for (k, size) in size.into_iter().enumerate() {
                let is = long(rows, k).max(1e-6);
                rows.iter_mut().for_each(|row| row[k] *= size / is);
            }
        }
        all
    }
}
/// Three rows that take a thing to its place in the world.
pub(super) type Rows = [[f32; 4]; 3];

/// The shape of a thing, for the slot of the weapon.
pub(super) fn mesh(prop: Prop) -> (Vec<Vertex>, Vec<u32>) {
    use super::mesh::{emit, tube};
    let mut b = geometry::Batch::default();
    let block = |b: &mut geometry::Batch, a: V, c: V, color: u32| {
        b.color(color, 1.);
        let (mid, half) = ((a + c) * 0.5, (c - a) * 0.5);
        for (n, u, v) in [(X, Y, Z), (Y, Z, X), (Z, X, Y)] {
            for s in [1., -1.] {
                let of = |w: V| V(w.0 * half.0, w.1 * half.1, w.2 * half.2);
                for (p, q) in if s > 0. { [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] } else { [(-1., -1.), (-1., 1.), (1., 1.), (1., -1.)] } {
                    emit(b, mid + of(n) * s + of(u) * p + of(v) * q, n * s);
                }
            }
        }
    };
    match prop {
        Prop::Half => {
            // The spine is at X = 0, the pages look along Z.
            block(&mut b, V(0., -0.108, -0.002), V(0.150, 0.108, 0.002), 0x4a1c1a);
            block(&mut b, V(0.002, -0.102, 0.002), V(0.143, 0.102, 0.013), 0xb9ad94);
            for i in 0..13 {
                let y = 0.080 - i as f32 * 0.0125;
                let long = if i % 5 == 4 { 0.075 } else { 0.122 };
                block(&mut b, V(0.012, y, 0.0128), V(0.012 + long, y + 0.0035, 0.0134), 0x5d564a);
            }
        }
        Prop::Bottle => {
            tube(&mut b, Y * -0.105, Y * 0.085, 0.036, 0.036, 0x3a1f0c, 24);
            tube(&mut b, Y * 0.085, Y * 0.120, 0.036, 0.014, 0x3a1f0c, 24);
            tube(&mut b, Y * 0.120, Y * 0.185, 0.014, 0.013, 0x3a1f0c, 18);
            tube(&mut b, Y * -0.065, Y * 0.045, 0.0366, 0.0366, 0xa89b7c, 24);
        }
        Prop::Glass => {
            tube(&mut b, Y * -0.045, Y * -0.034, 0.034, 0.036, 0x8d979c, 24);
            for i in 0..24 {
                // The wall is thin, and one can look into it from above.
                let at = |k: i32, r: f32, y: f32| {
                    let a = k as f32 / 24. * std::f32::consts::TAU;
                    V(a.cos() * r, y, a.sin() * r)
                };
                b.color(0x7f8a90, 1.);
                for (r, s) in [(0.038, 1.), (0.0355, -1.)] {
                    let mut q = [at(i, r, -0.04), at(i, r, 0.045), at(i + 1, r, 0.045), at(i + 1, r, -0.04)];
                    if s < 0. {
                        q.reverse();
                    }
                    q.into_iter().for_each(|p| emit(&mut b, p, p.flat().unit() * s));
                }
                for p in [at(i, 0.0355, 0.045), at(i + 1, 0.0355, 0.045), at(i + 1, 0.038, 0.045), at(i, 0.038, 0.045)] {
                    emit(&mut b, p, Y);
                }
            }
        }
        Prop::Drink => tube(&mut b, Y * -0.030, Y * 0.008, 0.0345, 0.0350, 0x9a5518, 24),
        Prop::Pen => {
            tube(&mut b, Y * -0.062, Y * 0.060, 0.0050, 0.0046, 0x15161a, 12);
            tube(&mut b, Y * -0.082, Y * -0.062, 0.0010, 0.0046, 0x8a7440, 12);
        }
    }
    let vertices: Vec<Vertex> = b
        .corners()
        .map(|(p, n, c)| Vertex { position: p, normal: n, uv: [0.; 2], joints: [WEAPON as u8, 0, 0, 0], weights: [255, 0, 0, 0], tint: c.map(byte) })
        .collect();
    let indices = (0..vertices.len() as u32).step_by(4).flat_map(|q| [q, q + 1, q + 3, q + 1, q + 2, q + 3]).collect();
    (vertices, indices)
}

#[cfg(test)]
mod tests {
    use super::super::tests::{each, library};
    use super::*;

    const ACTS: [Act; 4] = [Act::Write, Act::Browse, Act::Pour, Act::Gaze];

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn his_hands_arrive_where_the_things_are_and_never_jump() {
        let mut lib = library();
        lib.habits = assets::find("habits.nac").and_then(|b| habit::Habits::read(&b).ok());
        each(|look, role, _, body| {
            if look != Look::Voss {
                return;
            }
            for act in ACTS {
                let mut last: Option<[V; 2]> = None;
                for i in 0..(act.span().unwrap_or(2. * WRITE) * 60.) as i32 {
                    let time = i as f32 / 60.;
                    let life = motion::Life { who: 1, ..Default::default() };
                    let m = Motion { act, last: act, time, last_time: time, blend: 1., life, ..Motion::default() };
                    let mut pose = lib.pose(&m, role);
                    before(&lib, &mut pose, &m);
                    let mut bones = body.bones(&lib.parents, &pose);
                    body.chores(&mut bones, &m);
                    let wrists = [Bone::R_HAND, Bone::L_ARM + 3].map(|b| bones[b].at);
                    for (k, grip) in both(act, time, bones[Bone::HEAD].at).into_iter().enumerate() {
                        let Some(g) = grip.filter(|g| g.much >= 1.) else { continue };
                        let off = (g.at - wrists[k]).len();
                        assert!(off < 0.07, "{act:?} at {time}: hand {k} is {off} m away from what it holds");
                    }
                    if let Some(last) = last {
                        for k in 0..2 {
                            let speed = (wrists[k] - last[k]).len() * 60.;
                            assert!(speed < 2.2, "{act:?} at {time}: hand {k} moves at {speed} m/s");
                        }
                    }
                    last = Some(wrists);
                }
            }
        });
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn bottle_and_glass_come_from_their_place_and_go_back_without_a_jump() {
        let mut lib = library();
        lib.habits = assets::find("habits.nac").and_then(|b| habit::Habits::read(&b).ok());
        each(|look, role, _, body| {
            if look != Look::Voss {
                return;
            }
            // He stands a little beside the exact place, as people who walked there do.
            let pose = |m: &Motion, p: V| body.place(&lib, m, role, p, X * -1., None);
            let table = body.table(0., |m| pose(m, O));
            assert_eq!(table.len(), 2);
            // All of the foot is on the stone: he stands 0.42 m from its edge.
            for (_, rows) in &table {
                assert!(rows[0][3] < -0.42 - 0.045, "over the edge at {}", rows[0][3]);
            }
            let mut last = table.clone();
            for i in 0..(Act::Pour.span().unwrap() * 120.) as i32 {
                let time = i as f32 / 120.;
                let m = Motion { act: Act::Pour, last: Act::Pour, time, last_time: time, blend: 1., ..Motion::default() };
                let held = body.holds(&m, &pose(&m, V(0.03, 0., 0.04)), &table);
                for (n, (prop, still)) in table.iter().enumerate() {
                    let now = held.iter().find(|h| h.0 == *prop).map_or(*still, |h| h.1);
                    let at = |rows: &Rows| V(rows[0][3], rows[1][3], rows[2][3]);
                    let speed = (at(&now) - at(&last[n].1)).len() * 120.;
                    assert!(speed < 2.2, "{prop:?} at {time}: {speed} m/s");
                    last[n].1 = now;
                }
            }
        });
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn book_and_pen_leave_their_places_and_come_back_without_a_jump() {
        let mut lib = library();
        lib.habits = assets::find("habits.nac").and_then(|b| habit::Habits::read(&b).ok());
        each(|look, role, _, body| {
            if look != Look::Voss {
                return;
            }
            let pose = |m: &Motion, p: V| body.place(&lib, m, role, p, X * -1., None);
            for (act, things) in [(Act::Browse, 2), (Act::Write, 1)] {
                // A row of books a little ahead of the hand and below it, and a desk.
                let table = body.rests(act, X * -1., 0.80, |at, _, _, _| Some(at + V(-0.12, -0.03, 0.)), |m| pose(m, O));
                assert_eq!(table.len(), things, "{act:?}");
                let at = |rows: &Rows| V(rows[0][3], rows[1][3], rows[2][3]);
                let mut last = table.clone();
                let mut away: f32 = 0.;
                // Writing goes round: twice, to see the pen come back.
                for i in 0..(act.span().unwrap_or(2. * WRITE) * 120.) as i32 {
                    let time = i as f32 / 120.;
                    let m = Motion { act, last: act, time, last_time: time, blend: 1., ..Motion::default() };
                    let held = body.holds(&m, &pose(&m, V(0.03, 0., 0.04)), &table);
                    assert!(held.len() == things || held.is_empty(), "{act:?} at {time}");
                    for (n, (prop, still)) in table.iter().enumerate() {
                        let now = held.get(n).map_or(*still, |h| h.1);
                        let speed = (at(&now) - at(&last[n].1)).len() * 120.;
                        // He sits there writing when it begins.
                        assert!(speed < 2.2 || i == 0, "{prop:?} at {time}: {speed} m/s");
                        // Never bent out of shape on the way.
                        for k in 0..3 {
                            let (long, was) = (V(now[0][k], now[1][k], now[2][k]).len(), V(still[0][k], still[1][k], still[2][k]).len());
                            assert!((long - was).abs() < 0.01, "{prop:?} at {time}: {long} long, not {was}");
                        }
                        away = away.max((at(&now) - at(still)).len());
                        last[n].1 = now;
                    }
                }
                assert!(away > 0.15, "{act:?}: it never left its place");
            }
        });
    }

    #[test]
    fn he_has_put_everything_back_before_he_walks_on() {
        for act in [Act::Browse, Act::Pour] {
            let end = act.span().unwrap();
            for grip in both(act, end, O).into_iter().flatten() {
                assert!(grip.much <= 0.01, "{act:?} ends with a hand in the air: {}", grip.much);
            }
        }
        let after = [BOTTLE_HELD.1, GLASS_HELD.1].into_iter().fold(0., f32::max);
        assert!(after < Act::Pour.span().unwrap());
    }
}
