//! The true mirror picture in the window that matters most: the room, the people in it and
//! the player, as clean glass throws them back.
//!
//! looking_glass.rs puts a second camera behind a mirror on the wall. Windows are larger, and
//! several often lie in one plane, so here it is the player's own camera that is folded over
//! at the glass. Its picture then fits pixel by pixel: what a pane mirrors at some place of
//! the screen is found at the same place of the folded picture.
//!
//! Glass mirrors little, so a picture of half the size and without small things will do. What
//! could be in it was found out at the start (outlook.rs), so rooms next door are not drawn
//! in vain. One plane gets this at a time. When another one becomes more important, the
//! picture fades out, changes over and fades in again, and meanwhile glass.frag has a simpler
//! answer.
use super::*;
use crate::glazing::{self, Sheet, Window};
use std::collections::BTreeSet;

extern "C" {
    fn glGenFramebuffers(n: i32, ids: *mut u32);
    fn glBindFramebuffer(t: u32, id: u32);
    fn glFramebufferTexture2D(t: u32, at: u32, kind: u32, tex: u32, level: i32);
    fn glCheckFramebufferStatus(t: u32) -> u32;
    fn glTexImage2D(
        k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8,
    );
    fn glActiveTexture(unit: u32);
    fn glDepthRange(min: f64, max: f64);
    fn glScissor(x: i32, y: i32, w: i32, h: i32);
    fn glGetFloatv(what: u32, values: *mut f32);
    fn glLoadMatrixf(values: *const f32);
    fn glGenRenderbuffers(n: i32, ids: *mut u32);
    fn glBindRenderbuffer(t: u32, id: u32);
    fn glRenderbufferStorageMultisample(t: u32, samples: i32, format: u32, w: i32, h: i32);
    fn glFramebufferRenderbuffer(t: u32, at: u32, kind: u32, id: u32);
    fn glBlitFramebuffer(
        x0: i32, y0: i32, x1: i32, y1: i32, to_x0: i32, to_y0: i32, to_x1: i32, to_y1: i32, what: u32, filter: u32,
    );
}
const FBO: u32 = 0x8d40;
const RENDERBUFFER: u32 = 0x8d41;
const SCISSOR: u32 = 0x0c11;
/// Fixed names of the picture and its distances, and the unit where glass.frag finds it.
const IMAGE: u32 = slots::WINDOWS.name;
const DEPTH: u32 = IMAGE + 1;
pub(super) const UNIT: u32 = slots::WINDOWS.unit;
/// How large the picture is compared to the screen: where glass is looked at straight, it
/// mirrors so little that nobody can tell, and at a flat angle, where it is nearly a mirror.
const SHARP: (f32, f32) = (0.26, 0.40);
/// Windows further away do without it, and from this distance on it counts only half: what
/// glass.frag puts together out of lamps, signs and a small picture of the room looks the
/// same from there.
const FAR: f32 = 14.;
const HALF: f32 = 6.;
/// How far away doors and devices are still mirrored, people, and the player.
const DOORS: f32 = 12.;
const PEOPLE: f32 = 12.;
const SELF: f32 = 9.;
/// A window that throws less light than this into the picture is not worth it: the share of
/// the screen it covers times the share of light that it mirrors.
const LEAST: f32 = 0.009;
/// What people write into the fourth channel of the picture. Everything else writes 1.
const PERSON: f32 = 9.;
/// Seconds to fade in or out.
const FADE: f32 = 0.16;

/// The plane that several windows share. `n` points to the side of the eye.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Plane {
    pub n: V,
    pub at: f32,
}
impl Plane {
    /// The face of a window that looks at the eye.
    pub fn of(w: &Window, eye: V) -> Self {
        let s = &w.sheet;
        let n = s.n * if (eye - s.p).dot(s.n) < 0. { -1. } else { 1. };
        Self { n, at: s.p.dot(n) + w.skin() }
    }
    pub fn same(&self, other: &Self) -> bool {
        self.n == other.n && (self.at - other.at).abs() < 0.02
    }
    fn away(&self, p: V) -> f32 {
        p.dot(self.n) - self.at
    }
    fn turn(&self, d: V) -> V {
        d - self.n * (2. * d.dot(self.n))
    }
    fn fold(&self, p: V) -> V {
        p - self.n * (2. * self.away(p))
    }
    /// The lamps whose picture lies within the sheet `s` of this plane, the nearest first.
    /// Whether something stands in front of them is not checked.
    pub fn lamps(&self, s: &Sheet, eye: V) -> Vec<usize> {
        let near = self.away(eye);
        let mut all: Vec<(f32, usize)> = Vec::new();
        for (i, l) in level().lamps.iter().enumerate().filter(|(_, l)| l.form != Form::Glow) {
            let (to, behind) = (self.fold(l.p) - eye, self.away(l.p));
            if behind < 0.05 || to.len() > 45. {
                continue;
            }
            // Where the line of sight to the picture meets the glass, and how large the lamp is there.
            let part = near / (near + behind);
            let d = eye + to * part - s.p;
            if d.dot(s.u).abs() < s.w + 0.8 * part && d.dot(s.v).abs() < s.h + 0.8 * part {
                all.push((to.len(), i));
            }
        }
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        all.into_iter().map(|a| a.1).collect()
    }
    /// The same as a matrix, column by column.
    fn matrix(&self) -> [f32; 16] {
        let n = [self.n.0, self.n.1, self.n.2];
        std::array::from_fn(|i| {
            let (row, column) = (i % 4, i / 4);
            match (row, column) {
                (3, 3) => 1.,
                (3, _) => 0.,
                (_, 3) => 2. * self.at * n[row],
                _ => (row == column) as u8 as f32 - 2. * n[row] * n[column],
            }
        })
    }
}

/// A projection that begins at a slanted plane instead of a few centimetres in front of the
/// camera. `cut`: that plane as the camera sees it; the camera is on its negative side.
/// Otherwise the wall behind the glass would stand in the picture.
fn slanted(mut m: [f32; 16], cut: [f32; 4]) -> [f32; 16] {
    let sign = |x: f32| if x > 0. { 1. } else if x < 0. { -1. } else { 0. };
    let q = [(sign(cut[0]) + m[8]) / m[0], (sign(cut[1]) + m[9]) / m[5], -1., (1. + m[10]) / m[14]];
    let dot: f32 = (0..4).map(|i| cut[i] * q[i]).sum();
    let c = cut.map(|x| x * 2. / dot);
    (m[2], m[6], m[10], m[14]) = (c[0], c[1], c[2] + 1., c[3]);
    m
}

/// The part of the screen that a sheet covers, as a polygon. Both directions run from -1 to 1.
pub(super) fn outline(camera: &hall::Camera, s: &Sheet) -> Vec<(f32, f32)> {
    let up = camera.up();
    let mut poly: Vec<V> = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)]
        .map(|(x, y)| {
            let d = s.p + s.u * (s.w * x) + s.v * (s.h * y) - camera.eye;
            V(d.dot(camera.right), d.dot(up), d.dot(camera.forward))
        })
        .to_vec();
    // Cut off what lies outside, one edge of the picture after the other.
    let edges: [&dyn Fn(V) -> f32; 5] = [
        &|p| p.2 - 0.06,
        &|p| p.2 * camera.wide - p.0,
        &|p| p.2 * camera.wide + p.0,
        &|p| p.2 * camera.tall - p.1,
        &|p| p.2 * camera.tall + p.1,
    ];
    for inside in edges {
        let mut kept = Vec::with_capacity(poly.len() + 1);
        for (i, a) in poly.iter().enumerate() {
            let b = poly[(i + 1) % poly.len()];
            let (da, db) = (inside(*a), inside(b));
            if da >= 0. {
                kept.push(*a);
            }
            if (da >= 0.) != (db >= 0.) {
                kept.push(*a + (b - *a) * (da / (da - db)));
            }
        }
        poly = kept;
    }
    poly.into_iter().map(|p| (p.0 / (p.2 * camera.wide), p.1 / (p.2 * camera.tall))).collect()
}
/// How much of the light glass throws back, by the cosine of the angle. The same as glassMirror
/// in glass.glsl.
fn mirrors(face: f32) -> f32 {
    let one = 0.043 + 0.957 * (1. - face.clamp(0., 1.)).powi(5);
    2. * one / (1. + one)
}
/// How much of the screen a polygon covers, from 0 to 1.
fn area(poly: &[(f32, f32)]) -> f32 {
    let sum: f32 = (0..poly.len()).map(|i| (poly[i], poly[(i + 1) % poly.len()])).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum();
    sum.abs() / 8.
}

#[derive(Default)]
pub(super) struct Mirrored {
    fb: u32,
    /// The same with four samples per pixel. The picture is small, and without them every
    /// lamp tube in it would be a row of dashes.
    fine: u32,
    buffers: [u32; 2],
    /// The size of the texture, and which part of it the picture fills.
    size: (i32, i32),
    part: f32,
    /// The plane whose picture is ready.
    plane: Option<Plane>,
    /// How much of it is shown, for a soft change from one plane to the next.
    share: f32,
    clock: f32,
}

/// What the renderer knows about the picture that is about to be drawn.
pub(super) struct Now {
    /// A single picture: nothing fades.
    pub single: bool,
    pub size: (i32, i32),
    pub metal: u32,
    pub angles: V,
    /// How the shadows of the moon are set up, see light.rs.
    pub skip: bool,
    pub focus: V,
}

impl Mirrored {
    /// The picture for a window in this plane: how much of it to use.
    pub fn share(&self, plane: &Plane) -> f32 {
        self.plane.filter(|p| p.same(plane)).map_or(0., |_| self.share)
    }
    /// Which part of the texture is in use, and how large a pixel of it is.
    pub fn part(&self) -> [f32; 3] {
        [self.part, 1. / self.size.0.max(1) as f32, 1. / self.size.1.max(1) as f32]
    }

    unsafe fn resize(&mut self, w: i32, h: i32) {
        if self.size == (w, h) {
            return;
        }
        if self.fb == 0 {
            glGenFramebuffers(1, &mut self.fb);
        }
        self.size = (w, h);
        glBindFramebuffer(FBO, self.fb);
        glActiveTexture(33984 + UNIT);
        for (name, format, kind, slot) in [(DEPTH, 0x81a6, 6402, 0x8d00), (IMAGE, 0x881a, 6408, 0x8ce0)] {
            glBindTexture(3553, name);
            for key in [10240, 10241] {
                glTexParameteri(3553, key, if name == IMAGE { 9729 } else { 9728 });
            }
            for key in [10242, 10243] {
                glTexParameteri(3553, key, 33071);
            }
            glTexImage2D(3553, 0, format, w, h, 0, kind, 5126, std::ptr::null());
            glFramebufferTexture2D(FBO, slot, 3553, name, 0);
        }
        assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "mirror picture of a window");
        if self.fine == 0 {
            glGenFramebuffers(1, &mut self.fine);
            glGenRenderbuffers(2, self.buffers.as_mut_ptr());
        }
        glBindFramebuffer(FBO, self.fine);
        for (id, format, slot) in [(self.buffers[0], 0x881a, 0x8ce0), (self.buffers[1], 0x81a6, 0x8d00)] {
            glBindRenderbuffer(RENDERBUFFER, id);
            glRenderbufferStorageMultisample(RENDERBUFFER, 2, format, w, h);
            glFramebufferRenderbuffer(FBO, slot, RENDERBUFFER, id);
        }
        glBindRenderbuffer(RENDERBUFFER, 0);
        assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "fine mirror picture of a window");
        glActiveTexture(33984);
    }

    /// The most important plane, and the windows in it that are in view, by number.
    fn choose(&self, g: &Game, camera: &hall::Camera) -> Option<(Plane, Vec<usize>)> {
        let mut planes: Vec<(f32, Plane, Vec<(f32, usize)>)> = Vec::new();
        for (k, w) in glazing::windows().iter().enumerate() {
            let s = &w.sheet;
            if (s.p - camera.eye).len() - s.w - s.h > FAR || !camera.sees(s.p, s.w.hypot(s.h)) || !w.whole(g) {
                continue;
            }
            let plane = Plane::of(w, camera.eye);
            let away = plane.away(camera.eye);
            // Seen from the place on it that is closest, a window is as good a mirror as it gets.
            let to = camera.eye - s.p;
            let (x, y) = (to.dot(s.u), to.dot(s.v));
            let near = V(x - x.clamp(-s.w, s.w), y - y.clamp(-s.h, s.h), away).len();
            let weight = area(&outline(camera, s)) * mirrors(away / near.max(0.01)) / (1. + (near / HALF).powi(2));
            if away < 0.03 || weight < LEAST * 0.1 {
                continue;
            }
            match planes.iter_mut().find(|p| p.1.same(&plane)) {
                Some(p) => p.2.push((weight, k)),
                None => planes.push((0., plane, vec![(weight, k)])),
            }
        }
        // Whoever covers much of the screen is only worth it if no wall is in front.
        let clear = |s: &Sheet, n: V| {
            let points = [(0., 0.), (-0.8, -0.6), (0.8, -0.6), (-0.8, 0.7), (0.8, 0.7)];
            let from = |(x, y): (f32, f32)| s.p + s.u * (s.w * x) + s.v * (s.h * y) + n * 0.12;
            bake::air().is_none_or(|air| points.into_iter().any(|p| air.tracer.clear(from(p), camera.eye)))
        };
        for (weight, plane, windows) in &mut planes {
            windows.sort_by(|a, b| b.0.total_cmp(&a.0));
            windows.truncate(12);
            windows.retain(|(_, k)| clear(&glazing::windows()[*k].sheet, plane.n));
            *weight = windows.iter().map(|s| s.0).sum::<f32>();
            // The one that is shown stays until another one is clearly more important.
            if self.plane.is_some_and(|p| p.same(plane)) {
                *weight *= 1.6;
            }
        }
        let best = planes.into_iter().filter(|p| p.0 > LEAST).max_by(|a, b| a.0.total_cmp(&b.0))?;
        Some((best.1, best.2.into_iter().map(|(_, k)| k).collect()))
    }

    /// Draw what the most important windows mirror. Leaves its own target bound.
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn look(
        &mut self,
        scene: &Scene,
        g: &Game,
        camera: &hall::Camera,
        now: Now,
        actors: &[stage::Actor],
        figure: &actor::hero::Figure,
        stream: &mut geometry::Stream,
        veil: &mut hologram::Hologram,
    ) {
        let step = (g.clock - self.clock).clamp(0., 0.1) / FADE;
        self.clock = g.clock;
        let best = self.choose(g, camera);
        let stays = match (&self.plane, &best) {
            (Some(a), Some((b, _))) => a.same(b),
            _ => false,
        };
        if stays {
            self.share = (self.share + step).min(1.);
        } else {
            self.share -= step;
            if self.share <= 0. || now.single {
                self.share = 0.;
                self.plane = best.as_ref().map(|b| b.0);
            }
        }
        if now.single {
            self.share = 1.;
        }
        // While it fades out, the old plane still needs its windows.
        let Some(plane) = self.plane.filter(|p| p.away(camera.eye) > 0.02) else {
            self.plane = None;
            return;
        };
        let windows: Vec<usize> = match best {
            Some((_, windows)) if stays || now.single => windows,
            _ => (glazing::windows().iter().enumerate())
                .filter(|(_, w)| Plane::of(w, camera.eye).same(&plane) && camera.sees(w.sheet.p, w.sheet.w.hypot(w.sheet.h)) && w.whole(g))
                .map(|(k, _)| k)
                .collect(),
        };
        let sheets: Vec<&Sheet> = windows.iter().map(|k| &glazing::windows()[*k].sheet).collect();
        // The part of the screen with glass in it.
        let (mut low, mut high) = ([1f32; 2], [-1f32; 2]);
        for (x, y) in sheets.iter().flat_map(|s| outline(camera, s)) {
            low = [low[0].min(x), low[1].min(y)];
            high = [high[0].max(x), high[1].max(y)];
        }
        if low[0] >= high[0] || low[1] >= high[1] {
            self.plane = None;
            return;
        }
        let full = |size: i32| ((size as f32 * SHARP.1) as i32).max(2);
        self.resize(full(now.size.0), full(now.size.1));
        let (mut sum, mut all) = (0., 1e-5);
        for s in &sheets {
            let covers = area(&outline(camera, s));
            sum += covers * mirrors(plane.away(camera.eye) / (camera.eye - s.p).len());
            all += covers;
        }
        let strong = ((sum / all - 0.12) / 0.3).clamp(0., 1.);
        self.part = (SHARP.0 + (SHARP.1 - SHARP.0) * strong) / SHARP.1;
        let (w, h) = ((self.size.0 as f32 * self.part) as i32, (self.size.1 as f32 * self.part) as i32);

        // The folded camera, narrowed to that part.
        let eye = plane.fold(camera.eye);
        let folded = hall::Camera { eye, forward: plane.turn(camera.forward), right: plane.turn(camera.right), ..*camera };
        let up = plane.turn(camera.up());
        let ray = |x: f32, y: f32| folded.forward + folded.right * (x * camera.wide) + up * (y * camera.tall);
        let forward = ray((low[0] + high[0]) * 0.5, (low[1] + high[1]) * 0.5).unit();
        let right = (folded.right - forward * folded.right.dot(forward)).unit();
        let mut view = hall::Camera { eye, forward, right, wide: 0., tall: 0. };
        for (x, y) in [(low[0], low[1]), (low[0], high[1]), (high[0], low[1]), (high[0], high[1])] {
            let d = ray(x, y);
            let deep = d.dot(forward).max(1e-3);
            view.wide = view.wide.max((d.dot(right) / deep).abs() * 1.02);
            view.tall = view.tall.max((d.dot(view.up()) / deep).abs() * 1.02);
        }

        let (mut project, mut place) = ([0f32; 16], [0f32; 16]);
        glGetFloatv(0x0ba7, project.as_mut_ptr());
        glGetFloatv(0x0ba6, place.as_mut_ptr());
        // The glass as the folded camera sees it: it looks at its back.
        let n = plane.n;
        let row = |i: usize| -(place[i] * n.0 + place[4 + i] * n.1 + place[8 + i] * n.2);
        let cut = [row(0), row(1), row(2), -plane.away(camera.eye)];

        // The hologram reads what is behind it, which does not work with several samples.
        let fine = !g.veil.any();
        glBindFramebuffer(FBO, if fine { self.fine } else { self.fb });
        glViewport(0, 0, w, h);
        glDepthRange(0., 1.);
        let pixel = |x: f32, all: i32| ((x.clamp(-1., 1.) * 0.5 + 0.5) * all as f32) as i32;
        let (x0, y0) = (pixel(low[0], w), pixel(low[1], h));
        glEnable(SCISSOR);
        let (x1, y1) = (pixel(high[0], w) + 1, pixel(high[1], h) + 1);
        glScissor(x0, y0, x1 - x0, y1 - y0);
        glClearColor(0.02, 0.022, 0.03, 1.);
        glClear(16640);

        glMatrixMode(5889);
        glPushMatrix();
        glLoadMatrixf(slanted(project, cut).as_ptr());
        glMatrixMode(5888);
        glPushMatrix();
        glMultMatrixf(plane.matrix().as_ptr());
        let tell = |eye: V, angles: V| {
            glUseProgram(now.metal);
            glUniform3f(glGetUniformLocation(now.metal, b"cameraPos\0".as_ptr()), eye.0, eye.1, eye.2);
            glUniform3f(glGetUniformLocation(now.metal, b"cameraAngles\0".as_ptr()), angles.0, angles.1, angles.2);
        };
        let f = folded.forward;
        tell(eye, V(f.0.atan2(-f.2), f.1.asin(), 0.));

        // Only what the glass can see.
        let looks = || windows.iter().map(|k| scene.panes.outlooks.of(*k, glazing::windows()[*k].sheet.n.dot(plane.n)));
        let all = |list: fn(&outlook::Outlook) -> &Vec<usize>| looks().flat_map(list).copied().collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>();
        // A gap between two houses is not worth drawing the city for.
        let open = looks().flat_map(|o| &o.open).filter(|p| view.sees(**p, 3.)).count() > 5;
        let outside = lamps::at(g, camera.eye).shelter < 0.5;
        // Fine joints and the shadows of the moon do not show in there.
        let plain = |skip: bool| {
            for program in [scene.hall.program(), scene.litter.program] {
                light::configure(program, true, skip, now.focus);
            }
        };
        if !outside {
            plain(true);
        }
        scene.hall.pale(g, &view, &all(|o| &o.chunks), DOORS, stream);
        if outside && camera.eye.1 > -3. {
            // Puddles have no mirror picture in here, only the light of the lamps.
            scene.paving.draw(g, &scene.hall, &view, (now.size.0, now.size.1, false));
            glTexCoord3f(0., 0., 0.);
            props::draw(scene.props.as_ref(), g, &view);
        }
        scene.litter.pale(g, &view, &all(|o| &o.things));
        if open {
            scene.outside.pale(g, &view);
            scene.heaven(g, &folded, false);
        }
        if open || looks().any(|o| !o.signs.is_empty()) {
            scene.neon.draw(g, eye, false);
        }
        light::cargo(scene, g, Some(&scene.metal));
        if let (Some(cast), Some(slots)) = (&scene.cast, &scene.people) {
            let veiled = g.veil.any();
            let shown = |p: V| {
                let near = |s: &Sheet| {
                    let to = p - s.p;
                    s.p + s.u * to.dot(s.u).clamp(-s.w, s.w) * 0.95 + s.v * to.dot(s.v).clamp(-s.h, s.h) * 0.95 + n * 0.1
                };
                plane.away(p) > 0. && view.sees(p, 1.2) && bake::air().is_none_or(|air| sheets.iter().any(|s| air.tracer.clear(near(s), p + Y * 0.4)))
            };
            let fits = |a: &&stage::Actor| (a.p - eye).len() < PEOPLE && shown(a.p + Y * 0.9);
            // glass.frag must not take the small lights on their gear for lamps.
            cast.number(PERSON);
            for a in actors.iter().filter(|a| !(veiled && a.slung())).filter(fits) {
                slots.set(g, &lamps::at(g, a.p + Y * 1.1));
                cast.draw(a.look, &a.motion, a.p, a.facing, eye, false);
            }
            if cast.has_player() && plane.away(camera.eye) < SELF && view.sees(g.b.p + Y * 0.9, 1.3) {
                veil.lift(hologram::Part::Body, &folded, &figure.rods(), figure.fists(), w, h);
                slots.set(g, &lamps::at(g, g.b.p + Y * 1.1));
                cast.draw_player(figure, eye, false);
                if let Some(b) = g.grasped() {
                    scene.metal.set(g, &lamps::at(g, g.b.p + Y * 1.1));
                    scene.trinkets.in_hand(b, &figure.hand);
                }
                for a in actors.iter().filter(|a| veiled && a.slung()) {
                    cast.draw(a.look, &a.motion, a.p, a.facing, eye, false);
                }
                veil.lay();
            }
            cast.number(1.);
        }

        plain(now.skip);
        tell(camera.eye, now.angles);
        glUseProgram(0);
        if fine {
            glBindFramebuffer(0x8ca8, self.fine);
            glBindFramebuffer(0x8ca9, self.fb);
            glBlitFramebuffer(x0, y0, x1, y1, x0, y0, x1, y1, 16384, 9728);
            glBindFramebuffer(FBO, self.fb);
        }
        glDisable(SCISSOR);
        glPopMatrix();
        glMatrixMode(5889);
        glPopMatrix();
        glMatrixMode(5888);
        glActiveTexture(33984 + UNIT);
        glBindTexture(3553, IMAGE);
        glActiveTexture(33984);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn times(m: &[f32; 16], p: [f32; 4]) -> [f32; 4] {
        std::array::from_fn(|r| (0..4).map(|c| m[c * 4 + r] * p[c]).sum())
    }

    /// Looking along -Z from 1.6 m above the ground, with glass to the left.
    #[test]
    fn a_folded_camera_sees_everything_where_the_glass_mirrors_it() {
        let eye = V(0., 1.6, 0.);
        let glass = Plane { n: X, at: -2. };
        let (a, b, near, far) = (0.8f32, 0.5f32, 0.05f32, 250f32);
        let mut project = [0f32; 16];
        (project[0], project[5], project[10], project[11], project[14]) = (1. / a, 1. / b, -(far + near) / (far - near), -1., -2. * far * near / (far - near));
        let place = [1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., -eye.0, -eye.1, -eye.2, 1.];
        let cut = [-1., 0., 0., -glass.away(eye)];
        let through = slanted(project, cut);
        let fold = glass.matrix();
        for q in [V(3., 1., -4.), V(-1.5, 2., -9.), V(10., 0., -20.)] {
            let m = glass.fold(q);
            let plain = times(&project, times(&place, [m.0, m.1, m.2, 1.]));
            let folded = times(&through, times(&place, times(&fold, [q.0, q.1, q.2, 1.])));
            for i in 0..2 {
                assert!((plain[i] / plain[3] - folded[i] / folded[3]).abs() < 1e-3, "{q:?}: {plain:?} {folded:?}");
            }
            assert!(folded[2] > -folded[3], "{q:?} stands in front of the glass");
        }
        // A wall behind the glass is not in the picture.
        let q = [-2.3, 1., -4., 1.];
        let behind = times(&through, times(&place, times(&fold, q)));
        assert!(behind[2] < -behind[3], "{behind:?}");
    }

    #[test]
    fn a_window_covers_its_part_of_the_screen() {
        let camera = hall::Camera::new(Y * 1.6, 0., 0., 1.6, 0.5);
        let pane = |p: V, w: f32, h: f32| Sheet { p, n: Z, u: X, v: Y, w, h, make: glazing::Make::Plain };
        // Ten metres ahead the picture is 16 m wide and 10 m high.
        assert!((area(&outline(&camera, &pane(V(0., 1.6, -10.), 4., 2.5))) - 0.25).abs() < 1e-3);
        assert!((area(&outline(&camera, &pane(V(8., 1.6, -10.), 4., 2.5))) - 0.125).abs() < 1e-3);
        assert!((area(&outline(&camera, &pane(V(0., 1.6, -10.), 90., 90.))) - 1.).abs() < 1e-3);
        assert!(outline(&camera, &pane(V(0., 1.6, 10.), 4., 2.5)).is_empty());
    }
}
