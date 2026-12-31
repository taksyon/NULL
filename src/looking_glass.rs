//! Mirrors that really show the room, and the player in it.
//!
//! A mirror is a window into a room that does not exist: the same one, seen from a
//! camera that stands as far behind the glass as the real one stands in front of it.
//! So before the picture is drawn, everything is drawn once more from back there,
//! small, and cut to the exact outline of the glass. Then the result is pasted onto
//! the glass, every point where the line of sight went through.
//!
//! Only one mirror at a time does this, the nearest one in view.
use super::*;
use crate::clutter::Piece;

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
    fn glUniform4f(loc: i32, x: f32, y: f32, z: f32, w: f32);
}
const FBO: u32 = 0x8d40;
/// Size of the picture in the glass, and the fixed names of its two textures.
const SIZE: (i32, i32) = (1024, 1024);
const IMAGE: u32 = slots::MIRROR.name;
const DEPTH: u32 = IMAGE + 1;
/// Texture unit where the glass finds it.
const UNIT: u32 = slots::MIRROR.unit;
/// From further away it stays dark.
const FAR: f32 = 16.;

/// A mirror on a wall.
#[derive(Clone, Copy)]
struct Mirror {
    /// Middle of the glass, and the way it faces.
    mid: V,
    out: V,
    /// Half its width and height.
    half: (f32, f32),
    /// How far above the middle the round top begins; same as the height if square.
    arch: f32,
    /// Where something hit it, from -1 to 1 across the glass, if anything did.
    crack: Option<(f32, f32)>,
}
/// Plain mirrors without a model. `dress` hangs them up.
const PLAIN: [Mirror; 2] = [
    // Over the washing trough of the staff lockers.
    Mirror { mid: V(5.865, 1.86, -66.), out: V(-1., 0., 0.), half: (0.95, 0.44), arch: 0.44, crack: None },
    // The laundry, where somebody did not like what they saw.
    Mirror { mid: V(61.3, 1.55, -22.135), out: V(0., 0., -1.), half: (0.42, 0.58), arch: 0.58, crack: Some((0.24, 0.30)) },
];

/// The mirror of the consent room is a window from behind, so it has no plate (rooms/custody.rs).
const ONE_WAY: Mirror = Mirror { mid: V(12.6, 11.525, -49.388), out: V(0., 0., 1.), half: (1.57, 0.545), arch: 0.545, crack: None };

/// Every mirror of the level: the plain ones and the framed ones of clutter.rs.
fn mirrors() -> impl Iterator<Item = Mirror> {
    let framed = level().things.iter().filter(|t| t.item == Piece::Mirror).map(|t| {
        let out = V(t.turn.sin().round(), 0., t.turn.cos().round());
        // The glass inside the frame is a little smaller than the model.
        Mirror { mid: t.p + out * 0.030, out, half: (0.345, 0.555), arch: 0.27, crack: None }
    });
    PLAIN.into_iter().chain([ONE_WAY]).chain(framed)
}

/// Everything around the plain mirrors: a back plate, a thin frame, and in the
/// lockers a steel trough with taps and a strip light.
pub(super) fn dress(b: &mut fittings::Builder) {
    use fittings::{skin::*, Paint};
    const STEEL_EDGE: Paint = Paint(PLATE, 0x59626a, 0.35);
    for m in PLAIN {
        let side = V(-m.out.2, 0., m.out.0);
        let (w, h) = m.half;
        let deep = m.out.abs() * 0.028;
        // The plate starts at the wall and ends just behind the glass.
        b.brick(m.mid - m.out * 0.017, side.abs() * (w * 2.) + Y * (h * 2.) + deep, Paint(PLATE, 0x15181b, 1.));
        for s in [-1., 1.] {
            b.brick(m.mid + side * (s * (w + 0.012)) - m.out * 0.010, side.abs() * 0.024 + Y * (h * 2. + 0.048) + deep * 1.5, STEEL_EDGE);
            b.brick(m.mid + Y * (s * (h + 0.012)) - m.out * 0.010, side.abs() * (w * 2.) + Y * 0.024 + deep * 1.5, STEEL_EDGE);
        }
    }
    // The trough: a bowl of folded steel on two brackets.
    let (low, high) = (level::TROUGH.p - level::TROUGH.h, level::TROUGH.p + level::TROUGH.h);
    let floor = high.1 - 0.20;
    let steel = Paint(PLATE, 0x6d777e, 0.3);
    let part = |b: &mut fittings::Builder, x0: f32, x1: f32, z0: f32, z1: f32, y0: f32, y1: f32| {
        b.slab(V(x0, y0, z0), V(x1, y1, z1), steel);
    };
    part(b, low.0, high.0, low.2, high.2, floor - 0.02, floor);
    part(b, low.0, low.0 + 0.03, low.2, high.2, floor, high.1);
    part(b, high.0 - 0.09, high.0, low.2, high.2, floor, high.1);
    part(b, low.0 + 0.03, high.0 - 0.09, low.2, low.2 + 0.03, floor, high.1);
    part(b, low.0 + 0.03, high.0 - 0.09, high.2 - 0.03, high.2, floor, high.1);
    for z in [low.2 + 0.25, high.2 - 0.29] {
        b.slab(V(low.0 + 0.10, floor - 0.14, z), V(high.0, floor - 0.02, z + 0.04), Paint(PLATE, 0x2c3237, 0.7));
    }
    // The drain, down the wall into the floor.
    let mid = (low.2 + high.2) * 0.5;
    b.rod(V(high.0 - 0.2, floor - 0.02, mid), V(high.0 - 0.2, floor - 0.25, mid), 0.03, PLATE, 0x3a4046);
    b.rod(V(high.0 - 0.2, floor - 0.25, mid), V(high.0 - 0.05, floor - 0.32, mid), 0.03, PLATE, 0x3a4046);
    b.rod(V(high.0 - 0.05, floor - 0.32, mid), V(high.0 - 0.05, low.1, mid), 0.03, PLATE, 0x3a4046);
    // Three taps.
    for i in -1..=1 {
        let z = mid + i as f32 * 0.62;
        let foot = V(high.0 - 0.045, high.1, z);
        b.rod(foot, foot + Y * 0.12, 0.013, PLATE, 0x8e979d);
        b.rod(foot + Y * 0.12, foot + V(-0.15, 0.14, 0.), 0.012, PLATE, 0x8e979d);
        b.rod(foot + V(-0.15, 0.145, 0.), foot + V(-0.15, 0.105, 0.), 0.012, PLATE, 0x8e979d);
        b.rod(foot + V(0., 0.05, 0.03), foot + V(0., 0.05, 0.065), 0.017, PLATE, 0x5b2f2c);
    }
}

#[derive(Default)]
pub(super) struct LookingGlass {
    fb: u32,
    program: u32,
    /// The mirror whose picture is ready.
    shown: Option<Mirror>,
}

/// Is there a free line of sight to the middle or to one of the sides?
fn clear(g: &Game, eye: V, m: &Mirror) -> bool {
    let side = V(-m.out.2, 0., m.out.0) * (m.half.0 * 0.9);
    [O, side, side * -1.].into_iter().any(|s| visible(&g.w, eye, m.mid + m.out * 0.05 + s))
}

impl LookingGlass {
    unsafe fn load(&mut self) {
        self.program = compile(
            "#version 120\nvarying vec2 at;varying vec3 p;\nvoid main(){at=gl_MultiTexCoord0.xy;p=gl_Vertex.xyz;gl_Position=ftransform();}",
            include_str!("looking_glass.frag"),
        );
        glUseProgram(self.program);
        surface::sampler(self.program, "wear", 1);
        surface::sampler(self.program, "image", UNIT as i32);
        glGenFramebuffers(1, &mut self.fb);
        glBindFramebuffer(FBO, self.fb);
        for (name, format, kind, slot) in [(IMAGE, 0x881a, 6408, 0x8ce0), (DEPTH, 0x81a6, 6402, 0x8d00)] {
            glBindTexture(3553, name);
            for key in [10240, 10241] {
                glTexParameteri(3553, key, if name == IMAGE { 9729 } else { 9728 });
            }
            for key in [10242, 10243] {
                glTexParameteri(3553, key, 33071);
            }
            glTexImage2D(3553, 0, format, SIZE.0, SIZE.1, 0, kind, 5126, std::ptr::null());
            glFramebufferTexture2D(FBO, slot, 3553, name, 0);
        }
        assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "mirror target");
        glActiveTexture(33984 + UNIT);
        glBindTexture(3553, IMAGE);
        glActiveTexture(33984);
        glBindTexture(3553, 1);
    }

    /// Draw what the nearest mirror in view shows. Leaves its own target bound.
    pub unsafe fn look(
        &mut self,
        scene: &Scene,
        g: &Game,
        camera: &hall::Camera,
        actors: &[stage::Actor],
        figure: &actor::hero::Figure,
        stream: &mut geometry::Stream,
        metal: u32,
        veil: &mut hologram::Hologram,
    ) {
        let facing = |m: &Mirror| {
            let to = camera.eye - m.mid;
            to.dot(m.out) > 0.04 && closer::looks(to.len()) < FAR && camera.sees(m.mid, m.half.0.max(m.half.1))
                // The one in the capsule hotel: first the quick question.
                && !(level::eastside::inside(m.mid) && level::eastside::hides(camera.eye, m.mid, 0.6))
                && clear(g, camera.eye, m)
        };
        let far = |m: &Mirror| (m.mid - camera.eye).len();
        self.shown = mirrors().filter(facing).min_by(|a, b| far(a).total_cmp(&far(b)));
        let Some(Mirror { mid, out: n, half, .. }) = self.shown else { return };
        if self.fb == 0 {
            self.load();
        }
        // The camera behind the glass looks straight out of it. The edges of its
        // picture are the edges of the glass, and what lies between them and the
        // camera (the wall!) is cut away.
        let away = (camera.eye - mid).dot(n);
        let eye = camera.eye - n * (2. * away);
        let yaw = n.0.atan2(-n.2);
        let right = V(yaw.cos(), 0., yaw.sin());
        let (x, y) = ((mid - eye).dot(right), (mid - eye).1);
        let view = hall::Camera {
            eye,
            forward: n,
            right,
            wide: (x.abs() + half.0) / away,
            tall: (y.abs() + half.1) / away,
        };
        glBindFramebuffer(FBO, self.fb);
        glViewport(0, 0, SIZE.0, SIZE.1);
        glDepthRange(0., 1.);
        glClearColor(0.03, 0.035, 0.05, 1.);
        glClear(16640);
        glMatrixMode(5889);
        glPushMatrix();
        glLoadIdentity();
        let edge = |v: f32| v as f64;
        glFrustum(edge(x - half.0), edge(x + half.0), edge(y - half.1), edge(y + half.1), edge(away), edge(away + 90.));
        glMatrixMode(5888);
        glPushMatrix();
        glLoadIdentity();
        glRotatef(yaw.to_degrees(), 0., 1., 0.);
        glTranslatef(-eye.0, -eye.1, -eye.2);
        let angles = |e: V, yaw: f32, pitch: f32| {
            glUseProgram(metal);
            glUniform3f(glGetUniformLocation(metal, b"cameraPos\0".as_ptr()), e.0, e.1, e.2);
            glUniform3f(glGetUniformLocation(metal, b"cameraAngles\0".as_ptr()), yaw, pitch, 0.);
        };
        angles(eye, yaw, 0.);

        scene.hall.draw(g, &view, hall::Eye::Glass(away), stream);
        scene.litter.draw(g, &view, stream, scene.legacy);
        light::cargo(scene, g, Some(&scene.metal));
        scene.pickups.draw(g, &view, &scene.metal);
        scene.trinkets.draw(g, &view, &scene.metal);
        if let (Some(cast), Some(slots)) = (&scene.cast, &scene.people) {
            let veiled = g.veil.any();
            for a in actors.iter().filter(|a| (a.p - mid).len() < 25. && !(veiled && a.slung()) && view.sees(a.p + Y * 0.9, 1.2)) {
                slots.set(g, &lamps::at(g, a.p + Y * 1.1));
                cast.draw(a.look, &a.motion, a.p, a.facing, eye, false);
            }
            // During Blackout a mirror shows the same hologram as everything else.
            if cast.has_player() {
                veil.lift(hologram::Part::Glass(half.1 / away), &view, &figure.rods(), figure.fists(), SIZE.0, SIZE.1);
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
        }

        let (f, p) = (camera.forward, camera.eye);
        angles(p, f.0.atan2(-f.2), f.1.asin());
        glUseProgram(0);
        glPopMatrix();
        glMatrixMode(5889);
        glPopMatrix();
        glMatrixMode(5888);
    }

    /// Paste the picture onto the glass.
    pub unsafe fn draw(&self) {
        let Some(Mirror { mid, out: n, half, arch, crack }) = self.shown else { return };
        // The right of the camera behind the glass, so the left of who looks at it.
        let right = V(-n.2, 0., n.0);
        glUseProgram(self.program);
        let (x, y) = crack.map_or((9., 9.), |c| c);
        glUniform4f(glGetUniformLocation(self.program, b"glass\0".as_ptr()), half.0, half.1, x * half.0, y * half.1);
        glBegin(9);
        let corner = |x: f32, y: f32| {
            glTexCoord3f(x / half.0 * 0.5 + 0.5, y / half.1 * 0.5 + 0.5, 0.);
            vertex(mid + right * x + Y * y);
        };
        corner(-half.0, -half.1);
        corner(half.0, -half.1);
        // The top is round.
        for i in 0..=16 {
            let a = i as f32 / 16. * std::f32::consts::PI;
            corner(a.cos() * half.0, arch + a.sin() * (half.1 - arch));
        }
        glEnd();
        glTexCoord3f(0., 0., 0.);
        glUseProgram(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mirrors hang flat on something solid, with room in front to stand and look.
    #[test]
    fn mirrors_hang_on_walls() {
        let l = level();
        let solid = |from: V, along: V| {
            l.w.iter().filter(|b| b.kind.floor() && b.kind != Kind::Glass).map(|b| b.ray(from, along)).fold(99., f32::min)
        };
        let mut seen = 0;
        for m in mirrors() {
            seen += 1;
            let side = V(m.out.2.abs(), 0., m.out.0.abs());
            for (x, y) in [(0., 0.), (-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
                let p = m.mid + side * (x * m.half.0 * 0.95) + Y * (y * m.half.1 * 0.95);
                assert!(solid(p, m.out * -1.) < 0.06, "no wall behind the mirror at {:?}", m.mid);
            }
            assert!(solid(m.mid, m.out) > 1.2, "nowhere to stand at {:?}", m.mid);
            for t in l.things.iter().filter(|t| t.item != Piece::Mirror) {
                // Furniture below may reach up to the frame.
                let glass = Block { p: m.mid, h: side * m.half.0 + Y * (m.half.1 * 0.9) + m.out.abs() * 0.03, kind: Kind::Prop };
                assert!(!t.bounds().overlaps(glass), "a {:?} covers the mirror at {:?}", t.item, m.mid);
            }
        }
        assert!(seen >= 5);
    }
}
