//! The player's own body, as seen when looking down in first person.
//!
//! It is the same body that throws the shadow, in the same pose: hero.rs has
//! already placed every bone for this frame. Seen from the eyes that body would be
//! in the way, though. The eyes sit in the middle of the head, and right below them
//! is the open collar. So [`own`] changes three things before it is drawn:
//!
//! 1. Head and arms shrink to a point inside the shoulders. A folded scarf that is
//!    otherwise hidden under the hood closes the collar ([`scarf`]). The arms in front of the
//!    camera are drawn separately (`Hero::raise`).
//! 2. The body leans away from the eyes. Soles stay exactly where the shadow and the
//!    footsteps are, and the higher a part is, the more it moves. This keeps the
//!    chest behind and below the camera, whatever the pose does with it.
//! 3. If the pose holds the shoulders too high for the eyes, as in a crouch, the
//!    whole body gets a little lower.
//!
//! Everything else is the ordinary scene: depth, lamps, rain, reflections.
use super::*;

/// Where the base of the neck belongs, seen from the eyes: metres behind and below.
const BEHIND: f32 = 0.17;
const BELOW: f32 = 0.22;
/// A slide is told by the leading boot ahead of the eyes. Looking level it would lie at the
/// very bottom of the picture, behind the row of powers, so the legs are raised by this many
/// metres for every metre they are ahead, counted from REACH in front of the eyes: just enough
/// for the toe cap to show above the blade, at the edge of sight, with the folded knee still
/// below the picture. Looking down at them, from SEEN on, they lie where they really are.
const RAISE: f32 = 0.24;
const REACH: f32 = 0.1;
const SEEN: f32 = -0.55;
/// The boot of the leading leg points ahead and up, and stood upright in the picture. A leg
/// that lies relaxed is turned about its own length, and its foot hangs inward: both by this
/// many radians, the leg at the hip and the foot at the ankle, so that the toes go to the right
/// and the boot leans to the right in the picture by about as many degrees. Hip, knee and ankle
/// stay where they are. Looking down it all turns back as the legs come down, or the toes would
/// lean into the crosshair.
const TILT: f32 = 0.6;
/// On the way down into a slide the leading leg shoots out from under the body, right along
/// the line the eyes look down. Whoever looks down at that moment would have the boot on the
/// crosshair. So the body of the eyes moves over until knee, ankle and toes of that leg are
/// this many metres left of the line. Lying, the leg is further out than that by itself.
const CLEAR: f32 = 0.15;
/// From this pitch down the crosshair lies where the leg passes, fully a fifth of a radian lower.
const PARTED: f32 = -0.56;
/// A sprinter who glances down should see the knees drive up and the boots strike ahead, in
/// the rhythm of the footsteps. The body of a sprint leans far forward, though, and leaning it
/// back for the eyes pushes hips and knees out of the picture below. So at a sprint the neck
/// is allowed this much closer to the eyes, and the legs are raised a little, as in a slide.
const NEARER: f32 = 0.1;
const STRIDE: f32 = 0.3;
/// Looking steeply down at a sprint, the boot that swings forward passes right through the
/// crosshair. From STEEP down each leg is turned outward about its hip by up to this many
/// radians, so the strides pass left and right of the crosshair instead.
const SPLAY: f32 = 0.42;
const STEEP: f32 = -0.8;
/// Straight down the crosshair lies between the hips, where the knees pass closest: from 77
/// degrees down the legs turn out by this much more.
const SHEER: f32 = 0.26;
/// How many times closer the lens in the mask (optic.rs) may show things before the own body
/// is left out of the picture.
const BARE: f32 = 1.02;
/// Above this pitch nothing of the body can be in the picture.
const LEVEL: f32 = -0.1;

/// Close the collar with a folded scarf. Without head and hood there would be an
/// opening to look into. From outside it is hidden under the hood.
pub(super) fn scarf(avatar: &mut Avatar) {
    /// Half its width in metres, every 30 degrees from the front to the back. It just
    /// touches the inside of the clothes.
    const RIM: [f32; 7] = [0.121, 0.131, 0.156, 0.190, 0.165, 0.118, 0.104];
    const AROUND: usize = 48;
    const ROWS: usize = 14;
    let neck = avatar.bind[Bone::NECK].at;
    // `t` runs from the middle to the rim, `a` once around.
    let at = |t: f32, a: f32| {
        let part = (a.sin().atan2(a.cos()).abs() / std::f32::consts::PI * 6.).min(5.999);
        let (i, k) = (part as usize, smooth(part.fract()));
        let wide = (RIM[i] + (RIM[i + 1] - RIM[i]) * k) * t;
        // Folds lie around the neck, not quite in circles.
        let fold = (t * 19. + 1.3 * (a + 0.6).sin() + 0.7 * (a * 3.).sin()).sin() * 0.007 * (t * 4.).min(1.);
        // It hangs lower in front than on the shoulders.
        let drop = 0.056 - 0.022 * a.sin().abs();
        neck + V(a.sin() * wide, -0.010 - drop * t * t + fold, a.cos() * wide)
    };
    let first = avatar.vertices.len() as u32;
    for row in 0..=ROWS {
        for i in 0..=AROUND {
            let (t, a) = (row as f32 / ROWS as f32, i as f32 / AROUND as f32 * std::f32::consts::TAU);
            let p = at(t, a);
            let t = t.max(0.02);
            let n = armor::cross(at(t + 0.01, a) - at(t - 0.01, a), at(t, a + 0.02) - at(t, a - 0.02)).unit();
            let n = if n.1 < 0. { n * -1. } else { n };
            avatar.vertices.push(Vertex {
                position: [p.0, p.1, p.2],
                normal: [n.0, n.1, n.2],
                // In the shade of the hood, more so towards the middle.
                uv: [0.45 + 0.45 * t, 0.],
                joints: [Bone::CHEST as u8, 0, 0, 0],
                weights: [255, 0, 0, 0],
                // The coated cloth of the hood, see suit.glsl.
                tint: [0x1a, 0x1d, 0x22, 10],
            });
        }
    }
    let wide = AROUND as u32 + 1;
    for q in (0..ROWS as u32).flat_map(|r| (0..AROUND as u32).map(move |i| first + r * wide + i)) {
        avatar.indices.extend([q, q + wide, q + 1, q + 1, q + wide, q + wide + 1]);
    }
}

/// Shrink a bone and everything glued to it to one point. Not quite to nothing, so
/// that the cloth still knows which way it faces.
fn fold(out: &mut [[f32; 4]], slot: usize, bind: V, to: V) {
    const TINY: f32 = 0.004;
    for (row, to) in out[slot * 3..slot * 3 + 3].iter_mut().zip([to.0, to.1, to.2]) {
        for x in &mut row[..3] {
            *x *= TINY;
        }
        row[3] = to - (row[0] * bind.0 + row[1] * bind.1 + row[2] * bind.2);
    }
}

/// Where a point of the unposed body is now.
fn place(palette: &[[f32; 4]], slot: usize, p: V) -> V {
    let at = |r: usize| {
        let m = palette[slot * 3 + r];
        m[0] * p.0 + m[1] * p.1 + m[2] * p.2 + m[3]
    };
    V(at(0), at(1), at(2))
}

/// The matrices of the posed body, changed for its owner's eyes at `eye`. `ahead` is
/// the level view direction and `floor` the height of the soles.
/// `lift` raises the legs of a slide, `tilt` turns its leading leg and foot, see TILT, and `part` moves them out of the crosshair, see RAISE and CLEAR.
/// `run` is how much of a sprint it is, and `splay` how far its legs are turned outward, see NEARER and SPLAY.
fn own(hero: &Hero, posed: &[[f32; 4]; HERO_SLOTS * 3], eye: V, ahead: V, floor: f32, lift: f32, tilt: f32, part: f32, run: f32, splay: f32) -> [[f32; 4]; HERO_SLOTS * 3] {
    let body = &hero.body.body;
    let mut out = *posed;
    let joint = |slot: usize| place(posed, slot, body.bind[slot].at);
    let neck = joint(Bone::NECK);
    let chest = joint(Bone::CHEST);
    // Hood and mask end up under the scarf, see `scarf`.
    let sunk = neck + (chest - neck) * 0.9 - ahead * 0.07;
    for slot in [Bone::NECK, Bone::HEAD] {
        fold(&mut out, slot, body.bind[slot].at, sunk);
    }
    for arm in [Bone::L_ARM, Bone::R_ARM] {
        let shoulder = joint(arm + 1);
        let sunk = shoulder + (chest - shoulder) * 0.12;
        for slot in arm + 1..arm + 10 {
            fold(&mut out, slot, body.bind[slot].at, sunk);
        }
    }
    // The turret goes with the head.
    fold(&mut out, TURRET, TURRET_SEAT.0, sunk);
    // The blade is in the hand, and that is drawn with the arms.
    fold(&mut out, WEAPON, O, sunk);

    // Lean and lower. Sideways the body bends like a pole. Backwards the hips take
    // most of it, which moves the knees out of the way and shows the boots.
    let goal = eye - ahead * (BEHIND - NEARER * run) - Y * BELOW;
    let tall = (neck.1 - floor).max(0.3);
    let squash = ((goal.1 - floor) / tall).clamp(0.4, 1.);
    let off = (goal - neck).flat();
    let back = ahead * off.dot(ahead);
    let aside = off - back;
    for (slot, m) in out.chunks_exact_mut(3).enumerate() {
        // How far up the body this bone starts, 0 at the soles and 1 at the neck.
        let top = match slot {
            0..BONES => joint(slot),
            WEAPON => sunk,
            TURRET => sunk,
            _ => place(posed, slot, hero.chains[(slot - SLOTS) / LINKS][(slot - SLOTS) % LINKS]),
        };
        let start = ((top.1 - floor) / tall).clamp(0., 1.);
        // The curve `t * (2 - t)` at that height, and how steep it is there. Bones
        // that meet in a joint agree about where the joint goes.
        let steep = (back * (2. - 2. * start) + aside) * (1. / tall);
        let step = back * (start * start);
        let up = m[1];
        for i in 0..4 {
            let height = if i == 3 { up[3] - floor } else { up[i] };
            m[0][i] += steep.0 * height;
            m[2][i] += steep.2 * height;
            m[1][i] = height * squash + if i == 3 { floor } else { 0. };
        }
        m[0][3] += step.0;
        m[2][3] += step.2;
        // The legs of a slide come up into the lower edge: the further ahead of the eyes,
        // the higher. Nothing behind the eyes sinks, because it starts a little ahead of them.
        if lift > 0. {
            for i in 0..4 {
                let along = ahead.0 * m[0][i] + ahead.2 * m[2][i] - if i == 3 { ahead.dot(eye) + REACH } else { 0. };
                m[1][i] += lift * along;
            }
        }
    }
    if tilt > 0. {
        let leg = Bone::L_LEG;
        let hip = place(&out, leg, body.bind[leg].at);
        let ankle = place(&out, leg + 2, body.bind[leg + 2].at);
        // First the whole leg about its own length, then the foot about the upright through the ankle.
        for (from, about, axis) in [(leg, hip, (ankle - hip).unit()), (leg + 2, ankle, Y * -1.)] {
            let (sin, cos) = (tilt.sin(), tilt.cos());
            for m in out[from * 3..(leg + 4) * 3].chunks_exact_mut(3) {
                for i in 0..4 {
                    let v = V(m[0][i], m[1][i], m[2][i]) - if i == 3 { about } else { O };
                    let v = v * cos + armor::cross(axis, v) * sin + axis * (axis.dot(v) * (1. - cos)) + if i == 3 { about } else { O };
                    (m[0][i], m[1][i], m[2][i]) = (v.0, v.1, v.2);
                }
            }
        }
    }
    let left = V(ahead.2, 0., -ahead.0);
    if splay > 0. {
        for (leg, side) in [(Bone::L_LEG, splay), (Bone::R_LEG, -splay)] {
            let hip = ahead.dot(place(&out, leg, body.bind[leg].at));
            for m in out[leg * 3..(leg + 4) * 3].chunks_exact_mut(3) {
                for i in 0..4 {
                    let along = ahead.0 * m[0][i] + ahead.2 * m[2][i] - if i == 3 { hip } else { 0. };
                    m[0][i] += left.0 * side * along;
                    m[2][i] += left.2 * side * along;
                }
            }
        }
    }
    if part > 0. {
        let mut least = CLEAR;
        for slot in Bone::L_LEG + 1..Bone::L_LEG + 4 {
            least = least.min((place(&out, slot, body.bind[slot].at) - eye).dot(left));
        }
        // Nothing at all while the leg is clear, and never a jump: the closer to the line
        // the leg comes, the more of the way it is moved.
        let over = left * (part * (CLEAR * smooth(1. - least.max(0.) / CLEAR) + (-least).max(0.)));
        for m in out.chunks_exact_mut(3) {
            m[0][3] += over.0;
            m[2][3] += over.2;
        }
    }
    out
}

impl Game {
    /// Does the player look at the world through their own eyes right now? During a
    /// Glitch the picture lags behind the body, which would show it from outside, and
    /// the dead fall over while their view stays up.
    ///
    /// Looking ahead or up there is nothing to see even in the widest picture (the
    /// test below makes sure), so the work is saved. Only where the legs can come up
    /// in front of the eyes is the body always there.
    ///
    /// The lens in the mask looks past the body: magnified, a thigh fills the whole glass,
    /// and the legs that a slide raises for the naked eye lie right across it. The glass
    /// is a fiftieth closer when they go, which is when the picture begins to grow. At
    /// the spyglass and on the way back from it the eyes are not where the body is.
    pub(in super::super::super) fn sees_own_body(&self) -> bool {
        let legs_up = self.glide.down > 0. || self.mantle.is_some() || self.staged() || self.holding();
        let naked = self.oculus.power() < BARE && !self.at_play() && !self.spyglass.leaves();
        (self.pitch < LEVEL || legs_up) && naked && !self.third && !self.menu && self.remote.is_none() && self.warping() <= 0. && self.hp > 0.
    }
}

impl Cast {
    /// Draw the body posed by [`Cast::pose_player`] for its owner's eyes.
    pub(in super::super::super) unsafe fn draw_own_body(&self, g: &Game, figure: &Figure, eye: V) {
        if let Some(hero) = &self.hero {
            let floor = g.b.p.1 + g.motion.trail;
            let palette = own(hero, &figure.palette, eye, g.dir_level(), floor, g.legs_raised(g.pitch), g.legs_tilted(g.pitch), g.legs_parted(g.pitch), g.legs_run(), g.legs_splayed(g.pitch));
            self.submit(&hero.body, &palette, DYE, eye, false, [0.; 3], [0.; 4]);
        }
    }
}

impl Game {
    /// How far the legs are raised towards the picture, see RAISE: only in a slide, and the
    /// less the further down the eyes look.
    fn legs_raised(&self, pitch: f32) -> f32 {
        RAISE * smooth(self.glide.down) * smooth((pitch - SEEN) / 0.5) + STRIDE * self.legs_run() * smooth((pitch - STEEP) / 0.4)
    }

    /// How far the leading leg and foot of a slide are turned in, see TILT.
    fn legs_tilted(&self, pitch: f32) -> f32 {
        TILT * smooth(self.glide.down) * smooth((pitch - SEEN) / 0.5)
    }

    /// How much of a sprint the legs are in, for the eyes, see NEARER: none of it in a slide.
    fn legs_run(&self) -> f32 {
        smooth(self.poise.rush) * (1. - smooth(self.glide.down))
    }

    /// How far the legs of a sprint are turned outward, see SPLAY: looking steeply down only.
    fn legs_splayed(&self, pitch: f32) -> f32 {
        self.legs_run() * (SPLAY * smooth((STEEP - pitch) / 0.2) + SHEER * smooth((STEEP - 0.55 - pitch) / 0.2))
    }

    /// How much the legs are kept out of the crosshair, see CLEAR: in a slide, looking down.
    /// The boot is on the line a third of the way down, so by then this is whole.
    fn legs_parted(&self, pitch: f32) -> f32 {
        smooth(self.glide.down / 0.3) * smooth((PARTED - pitch) / 0.2)
    }

    /// The view direction without its pitch. Works when looking straight down, too.
    fn dir_level(&self) -> V {
        V(self.yaw.sin(), 0., -self.yaw.cos())
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{hero, hold, library, street};
    use super::*;
    const W: usize = 26;
    const S: usize = 22;
    const D: usize = 7;
    const SHIFT: usize = 225;
    const CTRL: usize = 224;
    const SPACE: usize = 44;
    const LEAN: [usize; 2] = [27, 29];
    /// The tangent of the angle between the middle of the picture and its lower edge, at the usual field of view.
    const BOTTOM: f32 = 0.73;

    /// What a view of the body looks like in numbers.
    #[derive(Debug)]
    struct Sight {
        /// Distance along the view of the nearest point in the picture. The camera
        /// cuts off everything nearer than 0.05.
        near: f32,
        /// How much of the body is in the picture, 0..1.
        share: f32,
    }

    /// Every point of the body as its owner sees it, with the widest view allowed.
    fn sight(hero: &Hero, skin: &[Vertex], figure: &Figure, g: &Game, pitch: f32) -> Sight {
        let eye = g.eye();
        let palette = own(hero, &figure.palette, eye, g.dir_level(), g.b.p.1 + g.motion.trail, g.legs_raised(pitch), g.legs_tilted(pitch), g.legs_parted(pitch), g.legs_run(), g.legs_splayed(pitch));
        let (ahead, right) = (g.dir_level(), g.right());
        let forward = ahead * pitch.cos() + Y * pitch.sin();
        let up = Y * pitch.cos() - ahead * pitch.sin();
        let slope = 50f32.to_radians().tan();
        let (mut near, mut n) = (9f32, 0);
        for v in skin {
            let p = V(v.position[0], v.position[1], v.position[2]);
            let mut at = O;
            for k in 0..4 {
                at = at + place(&palette, v.joints[k] as usize, p) * (v.weights[k] as f32 / 255.);
            }
            let d = at - eye;
            let z = d.dot(forward);
            // A little more than the picture, for the triangles at its edge.
            if z > 0. && d.dot(up).abs() < z * slope + 0.02 && d.dot(right).abs() < z * slope * 1.78 + 0.02 {
                near = near.min(z);
                n += 1;
            }
        }
        Sight { near, share: n as f32 / skin.len() as f32 }
    }

    /// At the foot of a climbable route, facing it.
    fn on_route(g: &mut Game, id: usize) {
        let r = &crate::pipes::ROUTES[id];
        g.b.p = r.hang(r.foot.1 + 1.5) + r.out * 0.25;
        g.yaw = (-r.out.0).atan2(r.out.2);
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn the_body_stays_out_of_the_way_of_the_eyes() {
        let (hero, skin) = hero();
        let lib = library();
        let mut worst = Vec::new();
        let moves: [(&str, &[usize], fn(&mut Game)); 20] = [
            ("stand", &[], |_| {}),
            ("walk", &[W], |_| {}),
            ("sprint", &[W, SHIFT], |_| {}),
            ("strafe", &[D], |_| {}),
            ("back", &[S], |_| {}),
            ("crouch", &[CTRL], |_| {}),
            ("sneak", &[W, CTRL], |_| {}),
            ("slide", &[W, CTRL], |g| hold(g, &[W, SHIFT], 0.7, |_| {})),
            ("jump", &[W, SPACE], |_| {}),
            ("left", &[LEAN[0]], |_| {}),
            ("right", &[LEAN[1]], |_| {}),
            ("block", &[W], |g| g.guard_up(true)),
            ("cut", &[], |g| g.attack(true)),
            ("shoot", &[], |g| g.attack(false)),
            ("aim", &[W], |g| g.aim = true),
            ("turn", &[], |g| g.yaw += 1.2),
            ("carry", &[W], |g| g.poise.carry = 1.),
            ("pipe", &[W], |g| on_route(g, 0)),
            ("ladder", &[W], |g| on_route(g, 1)),
            ("leap", &[], |g| {
                g.b.p.1 += 4.;
                g.b.ground = false;
            }),
        ];
        for (name, keys, start) in moves {
            for pitch in [0., LEVEL, -0.4, -0.8, -1.2, -1.5] {
                let mut g = street();
                g.pitch = pitch;
                hold(&mut g, &[], 0.3, |_| {});
                start(&mut g);
                g.pitch = pitch;
                let mut figure = Figure::default();
                let mut n = 0;
                let mut sum = Sight { near: 9., share: 0. };
                hold(&mut g, keys, 0.8, |g| {
                    n += 1;
                    if n % 8 == 0 {
                        hero.stand(&lib, g, &mut figure);
                        let s = sight(&hero, &skin, &figure, g, pitch);
                        sum.near = sum.near.min(s.near);
                        sum.share = sum.share.max(s.share);
                    }
                });
                eprintln!("assert {name:8} {pitch:4} near {:.3} share {:.3}", sum.near, sum.share);
                worst.push((name, pitch, sum));
            }
        }
        for (name, pitch, s) in worst {
            assert!(s.near > 0.09, "{name} at {pitch}: {s:?}");
            if pitch >= LEVEL && !["slide", "pipe", "ladder"].contains(&name) {
                assert!(s.share < 0.01, "{name} looking level: {s:?}");
            }
        }
    }

    /// Where every joint of the posed body is, seen from the feet.
    fn joints(hero: &Hero, figure: &Figure, g: &Game) -> Vec<V> {
        let feet = g.b.p + Y * g.motion.trail;
        (0..BONES).map(|slot| place(&figure.palette, slot, hero.body.body.bind[slot].at) - feet).collect()
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn no_joint_of_the_body_jumps_in_a_slide_that_ends_at_any_moment() {
        let (hero, _) = hero();
        let lib = library();
        let mut worst = (0f32, 0, 0, 0usize, 0);
        let mut deep = (0f32, 0, 0, 0usize, 0);
        let ways: [&[usize]; 3] = [&[W, SHIFT], &[W, CTRL], &[]];
        // Slides from one step to the longest there is, and every way out of them: on into
        // the sprint, up into the crouch, and letting go of everything.
        for length in (1..100).step_by(3) {
            for (way, keys) in ways.iter().enumerate() {
                let mut g = street();
                hold(&mut g, &[W, SHIFT], 0.8, |_| {});
                let mut figure = Figure::default();
                hero.stand(&lib, &g, &mut figure);
                let mut last = joints(&hero, &figure, &g);
                let mut n = 0;
                let mut look = |g: &Game| {
                    hero.stand(&lib, g, &mut figure);
                    let now = joints(&hero, &figure, g);
                    for (slot, (a, b)) in last.iter().zip(&now).enumerate() {
                        let d = (*b - *a).len();
                        if d > worst.0 {
                            worst = (d, length, way, slot, n);
                        }
                    }
                    // `LIST=1 dev/test -v no_joint_of_the_body_jumps` names every fast step.
                    if std::env::var("LIST").is_ok() {
                        let far = |i: &usize| (now[*i] - last[*i]).len();
                        let i = (0..BONES).max_by(|a, b| far(a).total_cmp(&far(b))).unwrap();
                        if far(&i) > 0.15 {
                            eprintln!("len {length} way {way} step {n} joint {i} {:.3} {:?} down {:.2}", far(&i), g.motion.act, g.glide.down);
                        }
                    }
                    for (slot, at) in now.iter().enumerate() {
                        if at.1 < deep.0 {
                            deep = (at.1, length, way, slot, n);
                        }
                        if std::env::var("LIST").is_ok() && at.1 < -0.03 {
                            eprintln!("len {length} way {way} step {n} joint {slot} is {:.3} under the floor, down {:.2}", -at.1, g.glide.down);
                        }
                    }
                    last = now;
                    n += 1;
                };
                hold(&mut g, &[W, SHIFT, CTRL], length as f32 / 120., &mut look);
                hold(&mut g, keys, 0.7, &mut look);
            }
        }
        eprintln!("worst step {:.3} m: slide of {} steps, way out {}, joint {}, step {}", worst.0, worst.1, worst.2, worst.3, worst.4);
        eprintln!("deepest joint {:.3} m: slide of {} steps, way out {}, joint {}, step {}", deep.0, deep.1, deep.2, deep.3, deep.4);
        // The floor is solid for the body as well: the boot that swings through the drop went
        // 19 cm under it, and the one that pushes off on the way up 10.
        assert!(deep.0 > -0.03, "a joint is {:.3} m under the floor: slide of {} steps, way out {}, joint {}, step {}", -deep.0, deep.1, deep.2, deep.3, deep.4);
        // The boot of a sprint moves 15 cm in a step of 1/120 s, and the one that shoots out into
        // a slide 17. A hand that flips round the wrong way moved 39.
        assert!(worst.0 < 0.2, "a joint moved {:.3} m in one step: slide of {} steps, way out {}, joint {}, step {}", worst.0, worst.1, worst.2, worst.3, worst.4);
    }
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn looking_down_at_a_slide_no_leg_crosses_the_crosshair_and_the_legs_never_jump_aside() {
        let (hero, _) = hero();
        let lib = library();
        for degrees in [-36f32, -45., -52., -60.] {
            let pitch = degrees.to_radians();
            for keys in [&[W, CTRL][..], &[W, SHIFT][..]] {
                let mut g = street();
                g.pitch = pitch;
                hold(&mut g, &[W, SHIFT], 0.8, |_| {});
                let mut figure = Figure::default();
                let mut worst = (9f32, 0);
                let (mut last, mut fastest, mut n) = (0f32, 0f32, 0);
                let mut look = |g: &Game| {
                    hero.stand(&lib, g, &mut figure);
                    let (eye, ahead) = (g.eye(), g.dir_level());
                    let floor = g.b.p.1 + g.motion.trail;
                    let plain = own(&hero, &figure.palette, eye, ahead, floor, g.legs_raised(pitch), g.legs_tilted(pitch), 0., 0., 0.);
                    let palette = own(&hero, &figure.palette, eye, ahead, floor, g.legs_raised(pitch), g.legs_tilted(pitch), g.legs_parted(pitch), 0., 0.);
                    let moved = (palette[2][3] - plain[2][3]).hypot(palette[0][3] - plain[0][3]);
                    fastest = fastest.max((moved - last).abs());
                    last = moved;
                    let forward = ahead * pitch.cos() + Y * pitch.sin();
                    let at = |slot: usize| place(&palette, slot, hero.body.body.bind[slot].at) - eye;
                    // Only while the body is going down or lies. On the way up the legs come in
                    // under the body as in any crouch, and in the first steps it is still the
                    // boot of the sprint that swings below the crosshair, as it does in every run.
                    if g.slide > 0. && g.glide.down > 0.2 {
                        for leg in [Bone::L_LEG, Bone::R_LEG] {
                            for slot in leg + 1..leg + 3 {
                                for k in 0..=8 {
                                    let d = at(slot) + (at(slot + 1) - at(slot)) * (k as f32 / 8.);
                                    let z = d.dot(forward);
                                    // The middle line of shin and foot: the leg is 5 cm thick around it.
                                    let free = (d - forward * z).len() - 0.05 - z.max(0.) * 3f32.to_radians().tan();
                                    if z > 0. && free < worst.0 {
                                        worst = (free, n);
                                    }
                                }
                            }
                        }
                    }
                    n += 1;
                };
                hold(&mut g, &[W, SHIFT, CTRL], 0.5, &mut look);
                hold(&mut g, keys, 0.7, &mut look);
                eprintln!("pitch {degrees}: the nearest leg is {:.3} m clear of the ring, step {}; the legs move aside by {:.4} m a step at most", worst.0, worst.1, fastest);
                assert!(worst.0 > 0., "pitch {degrees}: a leg is {:.3} m inside the ring round the crosshair at step {}", -worst.0, worst.1);
                assert!(fastest < 0.03, "pitch {degrees}: the legs move aside by {fastest:.3} m in one step");
            }
        }
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn looking_level_the_boot_of_a_slide_leans_to_the_right_low_in_the_picture_never_jumps_and_stays_off_the_crosshair() {
        let (hero, skin) = hero();
        let lib = library();
        let foot = Bone::L_LEG + 2;
        // The leather of the leading boot: every point that hangs on the foot or the toes alone.
        let boot: Vec<&Vertex> = skin.iter().filter(|v| (v.joints[0] as usize == foot || v.joints[0] as usize == foot + 1) && v.weights[0] > 250).collect();
        assert!(boot.len() > 50, "the boot has {} points", boot.len());
        for degrees in [0f32, -5., -10., -15., -20., -25., -30., -35.] {
            let pitch = degrees.to_radians();
            for keys in [&[W, CTRL][..], &[W, SHIFT][..], &[][..]] {
                let mut g = street();
                g.pitch = pitch;
                hold(&mut g, &[W, SHIFT], 0.8, |_| {});
                let mut figure = Figure::default();
                // The nearest the boot comes to the crosshair, its highest point and its lean
                // while it lies, and the fastest the turning moves its toes in one step.
                let (mut free, mut high, mut lean, mut fastest) = (9f32, 9f32, (99f32, -99f32), 0f32);
                let mut last = 0f32;
                let mut look = |g: &Game| {
                    hero.stand(&lib, g, &mut figure);
                    let (eye, ahead) = (g.eye(), g.dir_level());
                    let palette = own(&hero, &figure.palette, eye, ahead, g.b.p.1 + g.motion.trail, g.legs_raised(pitch), g.legs_tilted(pitch), g.legs_parted(pitch), g.legs_run(), g.legs_splayed(pitch));
                    let forward = ahead * pitch.cos() + Y * pitch.sin();
                    let up = Y * pitch.cos() - ahead * pitch.sin();
                    let right = g.right();
                    // Where a point is in the picture: the tangents to the right of and above its middle.
                    let seen = |d: V| (d.dot(right) / d.dot(forward), d.dot(up) / d.dot(forward));
                    let mut top: Option<(f32, f32)> = None;
                    if g.glide.down > 0. {
                        for v in &boot {
                            let d = place(&palette, v.joints[0] as usize, V(v.position[0], v.position[1], v.position[2])) - eye;
                            if d.dot(forward) < 0.1 {
                                continue;
                            }
                            let t = seen(d);
                            free = free.min(t.0.hypot(t.1));
                            if top.is_none_or(|top| t.1 > top.1) {
                                top = Some(t);
                            }
                        }
                    }
                    // How far the turning has moved the toes from where the pose has them, and by
                    // how much that changes in one step.
                    let plain = own(&hero, &figure.palette, eye, ahead, g.b.p.1 + g.motion.trail, g.legs_raised(pitch), 0., g.legs_parted(pitch), g.legs_run(), g.legs_splayed(pitch));
                    let toes = hero.body.body.bind[foot + 1].at;
                    let moved = (place(&palette, foot + 1, toes) - place(&plain, foot + 1, toes)).len();
                    fastest = fastest.max((moved - last).abs());
                    last = moved;
                    if let (Some(t), true) = (top, g.glide.down >= 1. && g.slide > 0.) {
                        high = high.min(-t.1);
                        // Which way the boot stands in the picture: the long axis of all its points.
                        let at: Vec<(f32, f32)> = boot.iter().map(|v| seen(place(&palette, v.joints[0] as usize, V(v.position[0], v.position[1], v.position[2])) - eye)).collect();
                        let n = at.len() as f32;
                        let mid = at.iter().fold((0., 0.), |m, t| (m.0 + t.0 / n, m.1 + t.1 / n));
                        let (xx, xy, yy) = at.iter().fold((0., 0., 0.), |s, t| (s.0 + (t.0 - mid.0) * (t.0 - mid.0), s.1 + (t.0 - mid.0) * (t.1 - mid.1), s.2 + (t.1 - mid.1) * (t.1 - mid.1)));
                        let angle = 90. - (0.5 * (2. * xy).atan2(xx - yy)).to_degrees();
                        let angle = if angle > 90. { angle - 180. } else { angle };
                        lean = (lean.0.min(angle), lean.1.max(angle));
                    }
                };
                hold(&mut g, &[W, SHIFT, CTRL], 0.6, &mut look);
                hold(&mut g, keys, 0.7, &mut look);
                eprintln!("pitch {degrees}: the boot comes within {:.1} degrees of the crosshair, its top {:.0} degrees below the middle, leaning {:.0} to {:.0} degrees, turned by {fastest:.4} m a step at most", free.atan().to_degrees(), high.atan().to_degrees(), lean.0, lean.1);
                assert!(free > 4f32.to_radians().tan(), "pitch {degrees}: the boot comes within {:.1} degrees of the crosshair", free.atan().to_degrees());
                assert!(fastest < 0.03, "pitch {degrees}: the turning of the foot moves its toes {fastest:.3} m in one step");
                if degrees == 0. {
                    assert!(lean.0 > 18. && lean.1 < 40., "the lying boot leans {:.0} to {:.0} degrees to the right", lean.0, lean.1);
                    // The lower edge of the picture is 36 degrees below the middle. Upright, the boot stood up to 14 below it.
                    assert!(high > 0.32 && high < BOTTOM - 0.06, "the top of the lying boot is {:.0} degrees below the middle", high.atan().to_degrees());
                }
            }
        }
    }

    /// Every way of seeing that is not the naked own eye, tried in every step of a sprint
    /// looking down, of a slide, and of the way up from it.
    #[test]
    fn no_lens_spyglass_camera_or_view_from_behind_ever_shows_the_own_body_in_a_slide_or_a_sprint() {
        const STEP: f32 = 1. / 120.;
        for degrees in [0f32, -50., -89.] {
            let run = || {
                let mut g = street();
                g.pitch = degrees.to_radians();
                hold(&mut g, &[W, SHIFT], 1., |_| {});
                g
            };
            // The acts: the sprint, the slide, the way up from it.
            let acts = [(&[W, SHIFT][..], 0.3), (&[W, SHIFT, CTRL][..], 0.6), (&[W, SHIFT][..], 0.6)];
            // The naked eye sees them, or all that follows proves nothing. A camera and the
            // view from behind are tried in the same steps.
            let mut g = run();
            let mut n = [0; 3];
            for (act, (keys, seconds)) in acts.into_iter().enumerate() {
                for _ in 0..(seconds / STEP) as usize {
                    hold(&mut g, keys, STEP, |_| {});
                    let legs = g.glide.down > 0. || g.legs_run() > 0. && g.pitch < LEVEL;
                    n[act] += legs as usize;
                    assert!(g.sees_own_body() || !legs, "pitch {degrees}: the own eyes do not see the legs");
                    g.remote = Some(0);
                    assert!(!g.sees_own_body(), "pitch {degrees}: the own body is drawn for the eyes of a camera");
                    g.remote = None;
                    g.third = true;
                    assert!(!g.sees_own_body(), "pitch {degrees}: the legs for the own eyes are drawn from behind");
                    g.third = false;
                }
            }
            assert!(n[1] > 40 && n[2] > 5 && (n[0] > 20 || degrees == 0.), "pitch {degrees}: the legs were not there to be looked at, {n:?}");
            // The lens, turned in at the sprint, in the slide and on the way up.
            for (at, turns) in [(0, 1), (1, 1), (1, 6), (2, 1)] {
                let mut g = run();
                let mut n = [0; 3];
                for (act, (keys, seconds)) in acts.into_iter().enumerate() {
                    hold(&mut g, keys, 0.1, |_| {});
                    if act == at {
                        // On the way up the wheel has to wait for the slide to be over.
                        for _ in 0..240 {
                            if at != 2 || g.slide <= 0. {
                                break;
                            }
                            hold(&mut g, keys, STEP, |_| {});
                        }
                        (0..turns).for_each(|_| g.wheel(1));
                    }
                    hold(&mut g, keys, seconds - 0.1, |g| {
                        if g.oculus.power() >= BARE {
                            n[act] += (g.glide.down > 0. || g.legs_run() > 0.) as usize;
                            assert!(!g.sees_own_body(), "pitch {degrees}: the own body is drawn through the lens at {:.2}x", g.oculus.power());
                        }
                    });
                }
                // In the slide itself the wheel finds no eye free (optic.rs): the lens stays folded.
                assert!(if at == 1 { n[at] == 0 } else { n[at] > 5 }, "pitch {degrees}: the lens was not turned in while the legs were up, or opened in a slide, {n:?}");
            }
            // The spyglass, from the middle of a slide, and the way back from it.
            let mut g = run();
            hold(&mut g, &[W, SHIFT, CTRL], 0.3, |_| {});
            g.spy();
            let mut n = [0; 2];
            hold(&mut g, &[W, SHIFT, CTRL], 0.1, |g| {
                n[0] += (g.glide.down > 0.) as usize;
                assert!(!g.sees_own_body(), "pitch {degrees}: the own body is drawn on the way to the spyglass");
            });
            g.spy_key();
            hold(&mut g, &[W, SHIFT, CTRL], 0.3, |g| {
                if g.spyglass.leaves() {
                    n[1] += (g.glide.down > 0.) as usize;
                    assert!(!g.sees_own_body(), "pitch {degrees}: the own body is drawn on the way back from the spyglass");
                }
            });
            assert!(n[0] > 5 && n[1] > 5, "pitch {degrees}: no slide at the spyglass, {n:?}");
        }
    }

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn glancing_down_at_a_sprint_both_legs_come_into_the_picture_in_turn_and_none_crosses_the_crosshair() {
        let (hero, _) = hero();
        let lib = library();
        for degrees in [-30f32, -40., -50., -60., -68., -75., -82., -89.] {
            let pitch = degrees.to_radians();
            let mut g = street();
            g.pitch = pitch;
            hold(&mut g, &[W, SHIFT], 1., |_| {});
            let mut figure = Figure::default();
            let mut worst = (9f32, 0);
            // The highest each leg comes in the picture: the tangent of the angle below its middle.
            let mut high = [9f32; 2];
            let mut n = 0;
            hold(&mut g, &[W, SHIFT], 0.8, |g| {
                hero.stand(&lib, g, &mut figure);
                let (eye, ahead) = (g.eye(), g.dir_level());
                let palette = own(&hero, &figure.palette, eye, ahead, g.b.p.1 + g.motion.trail, g.legs_raised(pitch), g.legs_tilted(pitch), g.legs_parted(pitch), g.legs_run(), g.legs_splayed(pitch));
                let forward = ahead * pitch.cos() + Y * pitch.sin();
                let up = Y * pitch.cos() - ahead * pitch.sin();
                let at = |slot: usize| place(&palette, slot, hero.body.body.bind[slot].at) - eye;
                for (side, leg) in [Bone::L_LEG, Bone::R_LEG].into_iter().enumerate() {
                    for slot in leg..leg + 3 {
                        for k in 0..=8 {
                            let d = at(slot) + (at(slot + 1) - at(slot)) * (k as f32 / 8.);
                            let z = d.dot(forward);
                            // The hip is always there. Knee, shin and boot are what comes and goes.
                            if z > 0.05 && slot > leg {
                                high[side] = high[side].min(-d.dot(up) / z);
                            }
                            let free = (d - forward * z).len() - 0.05 - z.max(0.) * 3f32.to_radians().tan();
                            if z > 0. && free < worst.0 {
                                worst = (free, n);
                            }
                        }
                    }
                }
                n += 1;
            });
            eprintln!("pitch {degrees}: the nearest leg is {:.3} m clear of the ring, step {}; the legs come up to {:.0} and {:.0} degrees below the middle", worst.0, worst.1, high[0].atan().to_degrees(), high[1].atan().to_degrees());
            assert!(worst.0 > 0., "pitch {degrees}: a leg is {:.3} m inside the ring round the crosshair at step {}", -worst.0, worst.1);
            if degrees <= -40. {
                assert!(high[0] < BOTTOM && high[1] < BOTTOM, "pitch {degrees}: a leg stays below the picture, {high:?}");
            }
        }
    }
}
