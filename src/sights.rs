//! Draws what hijacked cameras (scan.rs) and trackers show through walls: people as
//! a scan with their bones inside, machines as a wire frame, a mark towards the
//! camera that sees them, and the light of the cameras that belong to the player.
use super::*;
use crate::scan::{Mood, Sight};

/// Colour of people with a tracker in them.
const TAGGED: u32 = 0xff6f3c;

/// Collects thin glowing strokes that always face the viewer.
struct Strokes {
    eye: V,
    /// The picture is not developed any further (LOW), so make it look the same here.
    plain: bool,
    lines: Vec<(V, V, f32, V, V)>,
}
impl Strokes {
    fn light(&self, c: u32, a: f32) -> V {
        let [r, g, b] = [16, 8, 0].map(|s| {
            let v = ((c >> s & 255) as f32 / 255.).powf(2.2) * a.max(0.);
            if self.plain { (v / (1. + 0.55 * v)).powf(1. / 2.2) * 0.7 } else { v }
        });
        V(r, g, b)
    }
    /// From `a` to `b`, `wide` metres across, with a strength at either end.
    fn add(&mut self, a: V, b: V, wide: f32, c: u32, from: f32, to: f32) {
        let ends = (self.light(c, from), self.light(c, to));
        self.lines.push((a, b, wide, ends.0, ends.1));
    }
    unsafe fn draw(&self) {
        glUseProgram(0);
        glBegin(7);
        for (a, b, wide, from, to) in &self.lines {
            let view = *a - self.eye;
            // Never thinner than about a pixel.
            let half = wide.max(view.len() * 0.0011) * 0.5;
            let side = cross(*b - *a, view).unit() * half;
            for (p, s, l) in [(*a, 1., from), (*b, 1., to), (*b, -1., to), (*a, -1., from)] {
                glColor4f(l.0, l.1, l.2, 1.);
                vertex(p + side * s);
            }
        }
        glEnd();
    }
}

/// Everybody to show: number, how they were seen, colour and strength.
fn figures(g: &Game) -> Vec<(usize, Sight, u32, f32)> {
    let mut all = Vec::new();
    for (i, b) in g.guards.iter().enumerate() {
        // Whoever the player holds is in plain view, and moved for the picture.
        if g.carry == Some(i) || g.poise.victim == Some(i) && g.poise.grab > 0. {
            continue;
        }
        let seen = g.sights.get(i).filter(|s| s.glow() > 0.);
        if let Some(s) = seen {
            all.push((i, s.clone(), s.mood.color(), s.glow()));
        }
        // A tracker follows people where no camera does.
        if b.marked > 0. && b.up() && seen.is_none_or(|s| s.by.is_none()) {
            let s = Sight { p: b.b.p, face: b.face, motion: b.motion, mood: Mood::of(b), ..Sight::default() };
            all.push((i, s, if b.boss { GOLD } else { TAGGED }, (b.marked / 3.).min(1.) * 0.9));
        }
    }
    all
}

/// The figures of one picture: the closest ones. Beyond that a crowd would only be a
/// cloud of dots, and every figure costs as much as a real person.
const CROWD: usize = 24;
/// Metres at which figures begin to fade, and at which they are gone.
const FAR: (f32, f32) = (50., 70.);

/// Before the people themselves are drawn, or everybody would hide a part of their
/// own body: all that is behind something. Expects blending to be on.
pub(super) unsafe fn behind(g: &Game, cast: Option<&actor::Cast>, camera: &hall::Camera, plain: bool) {
    let e = camera.eye;
    let mut figures = figures(g);
    figures.retain(|f| (f.1.p - e).len() < FAR.1 && camera.sees(f.1.p + Y * 0.9, 1.8));
    if figures.is_empty() {
        return;
    }
    figures.sort_by(|a, b| (a.1.p - e).len().total_cmp(&(b.1.p - e).len()));
    figures.truncate(CROWD);
    let mut ink = Strokes { eye: e, plain, lines: Vec::new() };
    glBlendFunc(1, 1);
    glDepthMask(0);
    glDepthFunc(516); // passes behind things
    for (i, s, c, glow) in &figures {
        let far = (s.p - e).len();
        // Somebody in plain view with a chair in front of the legs needs no bright
        // scan of those legs. A tracker has no such knowledge and always shows.
        let plainly = if s.by.is_some() { 0.3 + 0.7 * s.behind } else { 1. };
        let dim = plainly * s.light() * ((FAR.1 - far) / (FAR.1 - FAR.0)).clamp(0., 1.);
        let b = &g.guards[*i];
        if !stage::is_person(b) {
            machine(&mut ink, b, s, *c, *glow * dim, g.clock);
        } else if let Some(cast) = cast {
            let l = V((c >> 16 & 255) as f32, (c >> 8 & 255) as f32, (c & 255) as f32) * (1. / 255.);
            let l = V(l.0.powf(2.2), l.1.powf(2.2), l.2.powf(2.2));
            let bones = cast.scan(b.look, &s.motion, s.p, s.face, e, l * dim, [g.clock, s.haste, *glow, 0.]);
            // The bones are for close up. Far away they would fill the figure in.
            let close = (1. - (far - 9.) / 14.).clamp(0., 1.) * glow * dim;
            if close > 0. {
                for (a, b) in bones {
                    ink.add(a, b, 0.012, *c, 0.42 * close, 0.2 * close);
                }
            }
        }
        // Which camera it is that sees them: a short stroke in its direction, and the
        // faintest of lines on to it.
        if let Some(cam) = s.by.and_then(|k| g.cams.get(k)) {
            let glow = glow * dim;
            let from = s.p + Y * if b.up() { b.size().1 * 2. - 0.05 } else { 0.35 };
            let to = cam.p - from;
            let d = to.unit();
            ink.add(from + d * 0.3, from + d * to.len().min(1.3), 0.012, *c, 0.8 * glow, 0.);
            ink.add(from + d * 0.3, cam.p, 0.004, *c, 0.02 * glow, 0.10 * glow);
        }
    }
    ink.draw();
    glDepthFunc(513);
    glDepthMask(1);
}

/// After the people: a faint edge on those in plain view, and the light of the
/// player's cameras.
pub(super) unsafe fn over(g: &Game, cast: Option<&actor::Cast>, camera: &hall::Camera, plain: bool) {
    let ours: Vec<usize> = (0..g.cams.len()).filter(|&i| g.cam_ours(i) && g.remote != Some(i)).collect();
    if ours.is_empty() && g.remote.is_none() {
        return;
    }
    let e = camera.eye;
    glEnable(3042);
    glBlendFunc(1, 1);
    glDepthMask(0);
    // Only where the person has really been drawn.
    glDepthFunc(514);
    if let Some(cast) = cast {
        for (i, s, c, glow) in figures(g) {
            let b = &g.guards[i];
            if s.by.is_some() && s.behind < 0.9 && stage::is_person(b) && (s.p - e).len() < 30. && camera.sees(s.p + Y * 0.9, 1.3) {
                let l = V((c >> 16 & 255) as f32, (c >> 8 & 255) as f32, (c & 255) as f32) * (1. / 255.);
                cast.scan(b.look, &s.motion, s.p, s.face, e, l, [g.clock, 0., glow, 1.]);
            }
        }
    }
    glDepthFunc(513);
    let mut ink = Strokes { eye: e, plain, lines: Vec::new() };
    glUseProgram(0);
    glBegin(4);
    for &i in &ours {
        let lens = lens_of(&g.cams[i]);
        if (lens - e).len() > 50. {
            continue;
        }
        // It goes out softly in the last seconds, with a flutter as a warning.
        let left = g.cams[i].mine;
        let flutter = if left < 4. { 0.55 + 0.45 * (g.clock * 9.).sin() } else { 1. };
        cone(&ink, lens, g.cam_dir(i), flutter);
        // The glow around the lens.
        let up = cross(camera.right, camera.forward);
        let middle = ink.light(ICE, 0.5 * flutter);
        let at = lens - camera.forward * 0.12;
        for k in 0..16 {
            let edge = |k: i32| {
                let (s, c) = (k as f32 * std::f32::consts::TAU / 16.).sin_cos();
                at + camera.right * (0.2 * c) + up * (0.2 * s)
            };
            glColor4f(middle.0, middle.1, middle.2, 1.);
            vertex(at);
            glColor4f(0., 0., 0., 1.);
            vertex(edge(k));
            vertex(edge(k + 1));
        }
    }
    glEnd();
    // One bright line runs up and down through the cone.
    for &i in &ours {
        let (lens, d) = (lens_of(&g.cams[i]), g.cam_dir(i).unit());
        if (lens - e).len() > 30. {
            continue;
        }
        let side = V(-d.2, 0., d.0).unit();
        let up = cross(side, d);
        let tilt = (g.clock * 1.6 + i as f32).sin() * 0.42;
        let edge = |k: i32| {
            let s = k as f32 / 8.;
            lens + (d + side * (s * 0.62) + up * (tilt * (1. - s * s * 0.4))).unit() * 3.4
        };
        for k in -8..8 {
            let a = |k: i32| 0.06 * (1. - (k as f32 / 8.).powi(2));
            ink.add(edge(k), edge(k + 1), 0.01, ICE, a(k), a(k + 1));
        }
    }
    ink.draw();
    glDepthMask(1);
    glDisable(3042);
}

/// The front of a camera, where its ring of light is (see render.rs).
fn lens_of(c: &Cam) -> V {
    let ahead = c.face.flat().unit();
    c.p + Y * 0.10 + ahead * 0.36 - Y * 0.08
}
/// What a camera covers, as a wedge of dusty light. Nested shells, each fainter than
/// the one inside it, so that it has no hard edge.
unsafe fn cone(ink: &Strokes, lens: V, d: V, strength: f32) {
    let side = V(-d.2, 0., d.0).unit();
    let up = cross(side, d.unit());
    // Seen from inside or up close it would lie over the whole picture.
    let away = ((ink.eye - lens).len() / 4.).clamp(0.25, 1.);
    for shell in 1..=6 {
        let wide = shell as f32 * 0.085;
        let near = ink.light(ICE, 0.008 * strength * away);
        let rim = |k: i32| {
            let (s, c) = (k as f32 * std::f32::consts::TAU / 24.).sin_cos();
            lens + (d.unit() + side * (wide * c) + up * (wide * s)).unit() * (3.4 - wide)
        };
        for k in 0..24 {
            glColor4f(near.0, near.1, near.2, 1.);
            vertex(lens);
            glColor4f(0., 0., 0., 1.);
            vertex(rim(k));
            vertex(rim(k + 1));
        }
    }
}

/// Drones and turrets as a wire frame. Their real shape has already been drawn when
/// this comes, so the lines move a step towards the eye: that way only a wall hides
/// them, not the machine itself.
fn machine(ink: &mut Strokes, b: &Guard, s: &Sight, c: u32, glow: f32, clock: f32) {
    let eye = ink.eye;
    let near = |p: V| {
        let to = p - eye;
        eye + to * (1. - 0.9 / to.len().max(1.8))
    };
    let ahead = s.face.flat().unit();
    let side = V(-ahead.2, 0., ahead.0);
    let beat = 0.42 * glow * (0.85 + 0.15 * (clock * 5.).sin());
    let mut parts: Vec<(V, V, f32)> = Vec::new();
    let all = &mut parts;
    if b.role == Role::Drone {
        let m = s.p + Y * 0.3;
        ring(all, m, side, ahead, 0.26, 8, 0.8);
        ring(all, m, side, Y, 0.17, 8, 0.8);
        for (x, z) in [(-0.46, -0.38), (0.46, -0.38), (-0.46, 0.38), (0.46, 0.38)] {
            ring(all, m + side * x + ahead * z + Y * 0.07, side, ahead, 0.2, 10, 1.);
        }
        // The hull, and the arms that carry the rotors.
        for k in [-1., 1.] {
            all.push((m + side * (0.24 * k) + ahead * 0.3, m + side * (0.2 * k) - ahead * 0.32, 1.2));
            all.push((m + side * (0.24 * k) + ahead * 0.3, m + side * (-0.24 * k) + ahead * 0.3, 0.6));
            all.push((m + side * (0.2 * k) - ahead * 0.32, m + side * (-0.2 * k) - ahead * 0.32, 0.6));
            all.push((m + side * (0.16 * k) + ahead * 0.14, m + side * (0.46 * k) + ahead * 0.38 + Y * 0.07, 1.));
            all.push((m + side * (0.16 * k) - ahead * 0.14, m + side * (0.46 * k) - ahead * 0.38 + Y * 0.07, 1.));
        }
        // The lens.
        ring(all, m + ahead * 0.3, side, Y, 0.07, 8, 1.8);
    } else {
        for (x, z) in [(1., 0.), (-1., 0.), (0., 1.), (0., -1.)] {
            let out = side * x + ahead * z;
            all.push((s.p + out * 0.3 + Y * 0.03, s.p + out * 0.16 + Y * 0.35, 1.));
            all.push((s.p + out * 0.16 + Y * 0.35, s.p + out * 0.14 + Y * 0.8, 1.));
        }
        ring(all, s.p + Y * 1.05 + side * 0.17, ahead, Y, 0.24, 8, 0.7);
        ring(all, s.p + Y * 1.05 - side * 0.17, ahead, Y, 0.24, 8, 0.7);
        for (y, r) in [(0.03, 0.3), (0.35, 0.16), (0.8, 0.14)] {
            ring(all, s.p + Y * y, side, ahead, r, 10, 1.);
        }
        ring(all, s.p + Y * 1.05, ahead, Y, 0.24, 8, 1.);
        for x in [-0.1, 0.1] {
            all.push((s.p + Y * 1.05 + side * x, s.p + Y * 1.05 + side * x + ahead * 0.75, 1.6));
        }
    }
    for (a, b, k) in parts {
        ink.add(near(a), near(b), 0.014, c, beat * k, beat * k);
    }
}
/// A ring of straight pieces around `m`, in the plane of `u` and `v`.
fn ring(all: &mut Vec<(V, V, f32)>, m: V, u: V, v: V, r: f32, n: i32, k: f32) {
    let at = |i: i32| {
        let (s, c) = (i as f32 * std::f32::consts::TAU / n as f32).sin_cos();
        m + u * (r * c) + v * (r * s)
    };
    all.extend((0..n).map(|i| (at(i), at(i + 1), k)));
}
