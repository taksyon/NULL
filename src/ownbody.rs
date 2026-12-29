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
    // Cut from the same cloth as the front of the coat, right below it.
    let front = neck + V(0., -0.13, 0.12);
    let far = |v: &Vertex| (V(v.position[0], v.position[1], v.position[2]) - front).len();
    let cloth = avatar.vertices.iter().filter(|v| v.tint[3] == 0).min_by(|a, b| far(a).total_cmp(&far(b)));
    let Some(uv) = cloth.map(|v| v.uv) else { return };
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
            let d = p - neck;
            avatar.vertices.push(Vertex {
                position: [p.0, p.1, p.2],
                normal: [n.0, n.1, n.2],
                uv: [uv[0] + d.0 * 0.25, uv[1] + d.2 * 0.25],
                joints: [Bone::CHEST as u8, 0, 0, 0],
                weights: [255, 0, 0, 0],
                tint: [0; 4],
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
fn own(hero: &Hero, posed: &[[f32; 4]; HERO_SLOTS * 3], eye: V, ahead: V, floor: f32) -> [[f32; 4]; HERO_SLOTS * 3] {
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
    // The blade is in the hand, and that is drawn with the arms.
    fold(&mut out, WEAPON, O, sunk);

    // Lean and lower. Sideways the body bends like a pole. Backwards the hips take
    // most of it, which moves the knees out of the way and shows the boots.
    let goal = eye - ahead * BEHIND - Y * BELOW;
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
    pub(in super::super::super) fn sees_own_body(&self) -> bool {
        let legs_up = self.slide > 0. || self.mantle.is_some() || self.staged() || self.holding();
        (self.pitch < LEVEL || legs_up) && !self.third && !self.menu && self.remote.is_none() && self.warping() <= 0. && self.hp > 0.
    }
}

impl Cast {
    /// Draw the body posed by [`Cast::pose_player`] for its owner's eyes.
    pub(in super::super::super) unsafe fn draw_own_body(&self, g: &Game, figure: &Figure, eye: V) {
        if let Some(hero) = &self.hero {
            let floor = g.b.p.1 + g.motion.trail;
            let palette = own(hero, &figure.palette, eye, g.dir_level(), floor);
            self.submit(&hero.body, &palette, DYE, eye, false, [0.; 3], [0.; 4]);
        }
    }
}

impl Game {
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
        let palette = own(hero, &figure.palette, eye, g.dir_level(), g.b.p.1 + g.motion.trail);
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
}
