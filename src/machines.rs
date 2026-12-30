//! Surveillance cameras, sentry guns and drones as they really look: housings with screws,
//! seams, cables, glass and years of weather on them.
//!
//! tools/pack_machines.py makes machines.nac, the same kind of file as security.nac, with
//! machines in the place of people and parts that turn in the place of bones. So they can be
//! drawn by the program of the people (actor.frag), whose paint, glass and drops they share.
//! A copy of the game that lacks the file still has the plain ones of hall.rs and render.rs.
use super::*;
use crate::Role as Job;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Camera,
    Turret,
    Drone,
}
const NAMES: [(&str, Kind); 3] = [("camera", Kind::Camera), ("turret", Kind::Turret), ("drone", Kind::Drone)];

/// White lamps in the file show the state of a machine (`lanternColor` in actor.frag).
const STATE: u32 = 0xffffff;
/// Red while it works for the company, cyan while it works for the player.
const THEIRS: u32 = 0xff3a28;
const OURS: u32 = 0x67fff1;

/// From the joint of a camera to the middle of its lens, on a housing that looks ahead.
const LENS: V = V(0., -0.072, 0.352);
/// The hinge of a sentry gun is this high, and so far the barrels hang down without power.
const HINGE: f32 = 1.02;
const LIMP: f32 = 0.38;
/// The axles of a drone's rotors, as in tools/machine_shapes.py.
const ROTORS: [(f32, f32); 4] = [(-0.46, -0.38), (0.46, -0.38), (-0.46, 0.38), (0.46, 0.38)];
const AXLE: f32 = 0.064;

static READY: AtomicBool = AtomicBool::new(false);
/// Whether the machines of this file are there, so that nobody draws the plain ones as well.
pub(in super::super) fn ready() -> bool {
    READY.load(Relaxed)
}

/// The middle of the lens of a camera, or None if the plain ones are drawn.
pub(in super::super) fn lens(cam: &crate::Cam) -> Option<V> {
    ready().then(|| {
        let f = head_of(cam, tilt_of(cam))[1];
        f.at + f.turn.rotate(LENS)
    })
}

/// One kind of machine after upload.
struct Machine {
    kind: Kind,
    vao: u32,
    mesh: thin::Levels,
    lamps: Vec<squad::Lamp>,
}
pub(super) struct Machines {
    maps: [u32; 2],
    all: Vec<Machine>,
}

impl Machines {
    /// None without the file. A damaged one is an error, as everywhere.
    pub unsafe fn load(first: u32) -> Option<Self> {
        let bytes = assets::find("machines.nac")?;
        let parts = squad::read(&bytes, &NAMES).unwrap_or_else(|e| panic!("machines.nac: {e}"));
        let maps = upload_maps(&parts.first()?.1, first);
        let all = parts
            .iter()
            .map(|(kind, a)| {
                let (vao, mesh) = upload_all(a);
                Machine { kind: *kind, vao, mesh, lamps: squad::lamps(a) }
            })
            .collect();
        READY.store(true, Relaxed);
        Some(Self { maps, all })
    }
}

/// How one machine stands there: its parts, and what its lights do.
struct State {
    parts: Vec<Frame>,
    /// The colour of its white lamps, and how bright all of them are.
    color: u32,
    on: f32,
    /// Rotors that turn are only a haze: 1 an even one, 2 with the smear of the blades.
    turning: f32,
    /// Light along its edges, for what can be hacked (glow.rs).
    rim: V,
}

/// Turned around the axis `at`, as seen from the machine.
fn about(turn: Quat, at: V) -> Frame {
    Frame { turn, at: at - turn.rotate(at) }
}

/// A camera looks down at whoever it watches.
fn tilt_of(cam: &crate::Cam) -> f32 {
    -cam.face.unit().1.asin() * 0.6 + 0.12
}
/// Its foot and its housing, which hang on one joint.
fn head_of(cam: &crate::Cam, tilt: f32) -> [Frame; 2] {
    let ahead = cam.face.flat().unit();
    let (yaw, at) = (Quat::yaw(ahead.0.atan2(ahead.2)), cam.p + Y * 0.10 - ahead * 0.2);
    [Frame { turn: yaw, at }, Frame { turn: yaw.then(Quat::about(X, tilt)), at }]
}
/// A dead one hangs its head.
fn watcher(g: &Game, i: usize) -> State {
    let cam = &g.cams[i];
    State {
        parts: head_of(cam, if cam.dead { 0.95 } else { tilt_of(cam) }).to_vec(),
        color: if g.cam_ours(i) { OURS } else { THEIRS },
        on: (g.cam_live(i) || g.cam_ours(i)) as u8 as f32,
        turning: 0.,
        rim: glow::rim(g, i),
    }
}

/// Whose side a machine is on. The player sees it at its lamps.
fn side_of(v: &Guard) -> u32 {
    if v.turned > 0. { OURS } else { THEIRS }
}
fn sentry(v: &Guard) -> State {
    let stand = Frame { turn: Quat::NONE, at: v.b.p };
    let fork = Frame { turn: Quat::yaw(v.face.0.atan2(v.face.2)), at: v.b.p };
    let droop = if v.up() { 0. } else { LIMP };
    State {
        parts: vec![stand, fork, fork.then(about(Quat::about(X, droop), Y * HINGE))],
        color: side_of(v),
        on: v.up() as u8 as f32,
        turning: 0.,
        rim: O,
    }
}

/// A drone leans into the way it flies and is never quite still. A dead one lies on the floor,
/// on one runner and the rim of a cage.
fn flyer(v: &Guard, clock: f32) -> State {
    let yaw = Quat::yaw(v.face.0.atan2(v.face.2));
    let (up, luck) = (v.up(), v.b.p.0 + v.b.p.2);
    let frame = if up {
        let lean = |a: f32, at: f32| a.clamp(-4., 4.) * 0.05 + 0.02 * (clock * 1.7 + luck + at).sin();
        let tilt = Quat::about(X, lean(v.b.v.2, 0.)).then(Quat::about(Z, lean(-v.b.v.0, 2.)));
        Frame { turn: tilt.then(yaw), at: v.b.p + Y * (0.3 + 0.04 * (clock * 2.3 + v.b.p.0).sin()) }
    } else {
        Frame { turn: yaw.then(Quat::about(Z, 0.27)), at: v.b.p + Y * 0.215 }
    };
    let rotor = |(i, (x, z)): (usize, (f32, f32))| {
        let turn = if up { clock * 31. * if i % 2 == 0 { 1. } else { -1. } } else { luck * 3. + i as f32 };
        frame.then(about(Quat::yaw(turn % std::f32::consts::TAU), V(x, AXLE, z)))
    };
    State {
        parts: std::iter::once(frame).chain(ROTORS.into_iter().enumerate().map(rotor)).collect(),
        color: side_of(v),
        on: up as u8 as f32,
        // Without the smear for whoever asked for a picture that does not flicker.
        turning: if !up { 0. } else if lamps::calm() { 1. } else { 2. },
        rim: O,
    }
}

/// Where the searchlight of a drone is, beside its camera: as in tools/machine_shapes.py.
pub(super) fn searchlight(v: &Guard, clock: f32) -> V {
    let hull = flyer(v, clock).parts[0];
    hull.at + hull.turn.rotate(V(0.074, -0.076, 0.098))
}

impl Cast {
    /// Draw all machines in view. They are solid things of the world, so this belongs before
    /// everything that is blended over it. False if the file is not there.
    pub(in super::super) unsafe fn machines(&self, g: &Game, camera: &hall::Camera, slots: &lamps::Slots) -> bool {
        let Some(m) = &self.machines else { return false };
        let find = |kind: Kind| m.all.iter().find(|a| a.kind == kind);
        for i in (0..g.cams.len()).filter(|&i| camera.sees(g.cams[i].p, 1.2)) {
            let Some(machine) = find(Kind::Camera) else { continue };
            let s = watcher(g, i);
            slots.set(g, &lamps::at(g, g.cams[i].p));
            self.machine(machine, m.maps, &s, camera.eye);
            if s.on > 0. {
                // The ring of diodes is one lamp for the eye.
                let f = s.parts[1];
                self.shining.borrow_mut().push(beacon::Light { at: f.at + f.turn.rotate(LENS), out: f.turn.rotate(Z), color: s.color, on: 0.8, reach: beacon::Reach::Fixed });
            }
        }
        for (i, v) in g.guards.iter().enumerate() {
            if !matches!(v.role, Job::Drone | Job::Turret) || !camera.sees(v.b.p, 1.6) {
                continue;
            }
            let (kind, mut s) = if v.role == Job::Drone { (Kind::Drone, flyer(v, g.clock)) } else { (Kind::Turret, sentry(v)) };
            s.rim = glow::edge(g, i);
            let Some(machine) = find(kind) else { continue };
            slots.set(g, &lamps::at(g, v.b.p + Y * 0.6));
            self.machine(machine, m.maps, &s, camera.eye);
        }
        true
    }

    unsafe fn machine(&self, m: &Machine, maps: [u32; 2], s: &State, eye: V) {
        let program = &self.main;
        glUseProgram(program.id);
        let mut palette = Vec::with_capacity(s.parts.len() * 3);
        for f in &s.parts {
            let [x, y, z] = f.turn.axes();
            palette.extend([[x.0, y.0, z.0, f.at.0], [x.1, y.1, z.1, f.at.1], [x.2, y.2, z.2, f.at.2]]);
        }
        glUniform4fv(program.bones, palette.len() as i32, palette.as_ptr());
        // A drone flies about like a guard walks, the others hang where they are.
        let reach = if m.kind == Kind::Drone { beacon::Reach::Worn(1.) } else { beacon::Reach::Fixed };
        glUniform3f(program.torn, 0., 0., 1. - s.on * beacon::presence(reach, (s.parts[0].at - eye).len()));
        glUniform4fv(program.alive, 1, &[0., s.turning, 0., 0.]);
        glUniform3f(program.eye, eye.0, eye.1, eye.2);
        // Nobody has arms here that could throw a shadow on the rest.
        glUniform4fv(program.limbs, 20, [[0f32, -99., 0., 0.]; 20].as_ptr());
        glUniform3f(program.fingers, 0., 0., 0.);
        glUniform4fv(program.dye, 1, &[1., 1., 1., squad::CLOTHES]);
        glUniform3f(program.rim, s.rim.0, s.rim.1, s.rim.2);
        let lamps = m.lamps.iter().map(|l| {
            let at = carried(&palette, l.bone, l.at);
            let color = if l.color == STATE { s.color } else { l.color };
            beacon::Light { at, out: (carried(&palette, l.bone, l.at + l.out) - at).unit(), color, on: s.on, reach }
        });
        // One lamp shines on the machine itself: the ring of a camera, the red one of the others.
        let near = if m.kind == Kind::Camera {
            let f = s.parts[1];
            f.at + f.turn.rotate(LENS + Z * 0.012)
        } else {
            let lamps: Vec<_> = lamps.collect();
            let at = lamps.first().map_or(O, |l| l.at + l.out * 0.022);
            self.shining.borrow_mut().extend(lamps.into_iter().filter(|l| l.on > 0.));
            at
        };
        glUniform4fv(program.lantern, 1, &[near.0, near.1, near.2, -0.0011 * s.on.max(1e-3)]);
        let [r, g, b] = [16, 8, 0].map(|k| ((s.color >> k & 255) as f32 / 255.).powf(2.2));
        glUniform3f(program.lantern_color, r, g, b);
        for ((unit, _), map) in UNITS.into_iter().zip(maps) {
            glActiveTexture(33984 + unit);
            glBindTexture(3553, map);
        }
        let (first, count) = m.mesh.choose(closer::looks((s.parts[0].at - eye).len()));
        glBindVertexArray(m.vao);
        meter::drew(1, count);
        glDrawElements(4, count, 0x1405, (first as usize * 4) as *const c_void);
        glBindVertexArray(0);
        for (unit, usual) in UNITS {
            glActiveTexture(33984 + unit);
            glBindTexture(3553, usual);
        }
        glActiveTexture(33984);
        glUniform3f(program.rim, 0., 0., 0.);
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lens_of_a_camera_is_where_the_rules_look_from() {
        let g = Game::new();
        for i in 0..g.cams.len() {
            let f = watcher(&g, i).parts[1];
            let lens = f.at + f.turn.rotate(LENS);
            assert!((lens - g.cams[i].p).len() < 0.25, "camera {i}: {lens:?} instead of {:?}", g.cams[i].p);
        }
    }

    #[test]
    fn rotors_stay_on_their_axles() {
        let mut g = Game::new();
        let i = g.guards.iter().position(|v| v.role == Job::Drone).unwrap();
        for (clock, hp) in [(0.3, 1), (7.7, 1), (9., 0)] {
            g.guards[i].hp = hp;
            let s = flyer(&g.guards[i], clock);
            for (part, (x, z)) in s.parts[1..].iter().zip(ROTORS) {
                let axle = V(x, AXLE, z);
                let (hub, body) = (part.at + part.turn.rotate(axle), s.parts[0].at + s.parts[0].turn.rotate(axle));
                assert!((hub - body).len() < 1e-4, "a rotor flies beside its drone");
            }
        }
    }

    #[test]
    fn a_machine_without_power_is_dark_and_lets_its_head_hang() {
        let mut g = Game::new();
        let i = g.guards.iter().position(|v| v.role == Job::Turret).unwrap();
        let muzzle = |g: &Game| {
            let f = sentry(&g.guards[i]).parts[2];
            f.at + f.turn.rotate(V(0., HINGE, 0.7))
        };
        let before = muzzle(&g);
        assert!(sentry(&g.guards[i]).on == 1.);
        g.guards[i].hp = 0;
        assert!(sentry(&g.guards[i]).on == 0. && muzzle(&g).1 < before.1 - 0.2);
    }
}
