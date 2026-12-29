//! Which things Ghostwire could take from here, and how strongly they show it.
//!
//! A camera that can be hacked from where the player stands has a faint cyan edge
//! and a soft, slowly breathing halo around its lens. The one that Ghostwire would
//! take right now is brighter. Locks, breakers and machines do the same, but fainter
//! and only close to the crosshair. glow.rs draws it.
//!
//! The rule itself, [`Game::wired`] and [`Game::under_wire`], is the one that the
//! power uses (abilities.rs), so the glow can never promise something else. It only
//! looks: nothing in here changes the course of the game, and none of it is saved.
use super::*;

/// Something Ghostwire can take: its kind, and its number in the list of that kind.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Catch {
    Cam(usize),
    Guard(usize),
    Door(usize),
    Device(usize),
}
/// The same with where it is and how far the signal carries.
#[derive(Clone, Copy)]
pub struct Bait {
    pub what: Catch,
    pub at: V,
    reach: f32,
    /// A door or a wall panel is itself solid.
    solid: bool,
}
/// Metres from which a locked door counts wherever the crosshair rests on it. From
/// farther away its middle is close enough to the crosshair anyway.
const GATE: f32 = 8.;
/// How close to the crosshair something has to be, as the cosine of the angle: for
/// the power itself, and for the faint hint on things that are no cameras.
const AIMED: f32 = 0.965;
const AROUND: f32 = 0.93;
/// Without enough Flux for the power, this much of the glow is left.
const POOR: f32 = 0.3;

/// How one thing glows. Both values are eased, 0..1.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Gleam {
    /// It can be reached from here, as of the last look.
    near: bool,
    pub on: f32,
    /// Ghostwire would take this one.
    pub aim: f32,
}
#[derive(Clone, Default)]
pub struct Glimmer {
    /// In the order of `Game::cams`.
    pub cams: Vec<Gleam>,
    /// Everything else that glows at the moment.
    pub others: Vec<(Catch, Gleam)>,
    /// What Ghostwire would take right now.
    now: Option<Catch>,
    /// The camera that is looked for next.
    turn: usize,
    /// Falls to `POOR` while there is not enough Flux.
    pub charge: f32,
}
// It is made anew within half a second, so a saved game does not need it.
impl Store for Glimmer {
    fn put(&self, _: &mut Vec<u8>) {}
    fn get(_: &mut &[u8]) -> Option<Self> {
        Some(Self::default())
    }
    fn shape(out: &mut String) {
        out.push_str("Glimmer");
    }
}

impl Game {
    /// Everything Ghostwire works on with the present upgrades, wherever it is.
    pub fn baits(&self) -> Vec<Bait> {
        let mut out = Vec::new();
        let mut add = |what, at, reach, solid| out.push(Bait { what, at, reach, solid });
        for (i, c) in self.cams.iter().enumerate() {
            // Without power it neither glows nor answers.
            if !c.dead && self.live(c.circuit) {
                add(Catch::Cam(i), c.p, 45., false);
            }
        }
        for (i, g) in self.guards.iter().enumerate() {
            let puppet = self.has(Upgrade::Puppet)
                && g.hostile()
                && !matches!(g.role, Role::Warden | Role::Technician | Role::Protector);
            if g.up() && (g.machine() || puppet) {
                add(Catch::Guard(i), g.b.p + Y * (g.size().1), 30., false);
            }
        }
        for (i, door) in self.doors.iter().enumerate() {
            if door.lock != Lock::Free && door.lock != Lock::Shaft {
                add(Catch::Door(i), door.shut.p, 20., true);
            }
        }
        for (i, dev) in level().devices.iter().enumerate() {
            if matches!(dev.kind, Gadget::Breaker | Gadget::Generator) {
                add(Catch::Device(i), dev.p, 20., true);
            }
        }
        out
    }
    /// Does the signal get there from the player's eyes: close enough, and nothing
    /// in between?
    pub fn wired(&self, b: &Bait, scene: &[Block]) -> bool {
        let e = self.eye();
        let to = b.at - e;
        if to.len() >= b.reach {
            return false;
        }
        if b.solid {
            // Test just in front of it.
            wall(scene, e, to.unit()) > to.len() - 0.45
        } else {
            visible(scene, e, b.at)
        }
    }
    /// What Ghostwire would take right now: of all it can reach near the crosshair
    /// the one closest to it.
    pub fn under_wire(&self, scene: &[Block]) -> Option<Catch> {
        let (e, d) = (self.eye(), self.shot());
        let score = |b: &Bait| (b.at - e).unit().dot(d);
        let mut near: Vec<(f32, Bait)> =
            self.baits().into_iter().map(|b| (score(&b), b)).filter(|(s, _)| *s > AIMED).collect();
        near.sort_by(|a, b| b.0.total_cmp(&a.0));
        let best = near.into_iter().find(|(_, b)| self.wired(b, scene)).map(|(_, b)| b.what);
        best.or_else(|| self.lock_ahead(e, d, scene))
    }
    /// The locked door that the crosshair rests on. The gate of the vault is six metres tall,
    /// and its middle is far above somebody who stands in front of it and looks at it.
    fn lock_ahead(&self, e: V, d: V, scene: &[Block]) -> Option<Catch> {
        let solid = wall(scene, e, d);
        let locked = |door: &Door| door.lock != Lock::Free && door.lock != Lock::Shaft;
        let hit = |door: &Door| door.shut.ray(e, d) < GATE.min(solid + 0.1);
        self.doors.iter().position(|door| locked(door) && hit(door)).map(Catch::Door)
    }

    /// Look around and let the glow follow, in the player's own time. Every camera is
    /// looked for about five times a second, one after the other.
    pub fn glimmer(&mut self, dt: f32, scene: &[Block]) {
        let mut gl = std::mem::take(&mut self.glimmer);
        gl.cams.resize(self.cams.len(), Gleam::default());
        // Through the eyes of a camera other marks count, see feed.rs.
        let away = self.remote.is_some();
        if self.beat.is_multiple_of(2) && !gl.cams.is_empty() {
            gl.turn = (gl.turn + 1) % gl.cams.len();
            let (i, c) = (gl.turn, &self.cams[gl.turn]);
            let bait = Bait { what: Catch::Cam(i), at: c.p, reach: 45., solid: false };
            // One without power has nothing to glow with.
            gl.cams[i].near = !c.dead && self.live(c.circuit) && self.wired(&bait, scene);
        }
        if self.beat.is_multiple_of(12) {
            gl.now = if away { None } else { self.under_wire(scene) };
            let (e, d) = (self.eye(), self.shot());
            let mut found: Vec<Catch> = self
                .baits()
                .iter()
                .filter(|b| !matches!(b.what, Catch::Cam(_)) && (b.at - e).unit().dot(d) > AROUND)
                .filter(|b| self.wired(b, scene))
                .map(|b| b.what)
                .collect();
            // What the power would take always glows, a tall gate as well (see `lock_ahead`).
            found.extend(gl.now.filter(|n| matches!(n, Catch::Door(_)) && !found.contains(n)));
            for (what, gleam) in &mut gl.others {
                gleam.near = found.contains(what);
            }
            for what in found {
                if !gl.others.iter().any(|o| o.0 == what) {
                    gl.others.push((what, Gleam { near: true, ..Gleam::default() }));
                }
            }
        }
        let ease = |x: &mut f32, to: bool| *x += (to as u8 as f32 - *x) * (dt * 6.).min(1.);
        for (i, c) in gl.cams.iter_mut().enumerate() {
            c.near &= !self.cams[i].dead;
            ease(&mut c.on, c.near && !away);
            ease(&mut c.aim, c.near && gl.now == Some(Catch::Cam(i)));
        }
        for (what, c) in &mut gl.others {
            ease(&mut c.on, c.near && !away);
            ease(&mut c.aim, c.near && gl.now == Some(*what));
        }
        gl.others.retain(|(_, c)| c.near || c.on > 0.01);
        let full = if self.energy >= self.cost(2) { 1. } else { POOR };
        gl.charge += (full - gl.charge) * (dt * 5.).min(1.);
        self.glimmer = gl;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::{arena, run};

    /// A plain with three cameras: one straight ahead, one to the side, one behind a wall.
    fn watched() -> Game {
        let mut g = arena();
        g.guards.truncate(1);
        g.b.p = O;
        let cam = level().cams[0].clone();
        for p in [V(0., 3., -14.), V(12., 3., -14.), V(-12., 3., -14.)] {
            g.cams.push(Cam { p, face: Z, off: 0., mine: 0., circuit: Circuit::Street, ..cam.clone() });
        }
        g.w.push(Block::new(V(-10., 2., -10.), V(4., 4., 0.2)));
        (g.yaw, g.pitch) = (0., 0.1);
        g
    }
    fn glow(g: &Game) -> Vec<(bool, bool)> {
        g.glimmer.cams.iter().map(|c| (c.on > 0.9, c.aim > 0.9)).collect()
    }

    #[test]
    fn cameras_glow_when_the_power_can_reach_them() {
        let mut g = watched();
        run(&mut g, 1.5);
        assert_eq!(glow(&g), [(true, true), (true, false), (false, false)]);
        // What is brightest is what the power takes.
        g.power(2);
        assert!(g.cams[0].mine > 0. && g.cams[1].mine == 0.);
        // Out of reach, smashed, or without power: nothing.
        g.b.p = V(0., 0., 34.);
        run(&mut g, 1.5);
        assert_eq!(glow(&g)[0], (false, false));
        g.b.p = O;
        g.cams[0].dead = true;
        run(&mut g, 1.5);
        assert_eq!(glow(&g), [(false, false), (true, false), (false, false)]);
        g.power[Circuit::Street as usize] = false;
        run(&mut g, 1.5);
        assert!(glow(&g).iter().all(|c| !c.0));
    }

    /// It used to cost Flux and promise a picture that was not there.
    #[test]
    fn a_camera_without_power_neither_glows_nor_can_be_taken() {
        let mut g = watched();
        g.power[Circuit::Street as usize] = false;
        run(&mut g, 1.5);
        let flux = g.energy;
        g.power(2);
        assert_eq!(glow(&g)[0], (false, false));
        assert!(g.cams[0].mine == 0. && g.energy == flux, "{}", g.msg);
        g.power[Circuit::Street as usize] = true;
        run(&mut g, 1.5);
        g.power(2);
        assert!(glow(&g)[0].1 && g.cams[0].mine > 0. && g.energy < flux);
    }

    /// It comes and goes softly, and is dim without Flux.
    #[test]
    fn the_glow_is_eased_and_follows_the_flux() {
        let mut g = watched();
        let mut last = 0.;
        for i in 0..240 {
            g.yaw = if i < 120 { 0. } else { 2. };
            run(&mut g, 1. / 119.);
            let aim = g.glimmer.cams[0].aim;
            assert!((aim - last).abs() < 0.06, "{last} to {aim}");
            last = aim;
        }
        assert!(last < 0.05 && g.glimmer.cams[0].on > 0.9 && g.glimmer.charge > 0.95);
        for _ in 0..120 {
            g.energy = 0.;
            run(&mut g, 1. / 119.);
        }
        assert!(g.glimmer.charge < 0.35);
    }

    #[test]
    fn locks_show_only_near_the_crosshair() {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        let i = g.doors.iter().position(|d| d.lock == Lock::Staff).unwrap();
        let shut = g.doors[i].shut;
        let out = if shut.h.0 < shut.h.2 { X } else { Z };
        g.b.p = shut.p - Y * shut.h.1 + out * 3.;
        g.b.ground = true;
        let to = (shut.p - g.eye()).unit();
        (g.yaw, g.pitch) = (to.0.atan2(-to.2), to.1.asin());
        run(&mut g, 1.);
        let door = |g: &Game| g.glimmer.others.iter().find(|o| o.0 == Catch::Door(i)).map(|o| o.1);
        assert!(door(&g).is_some_and(|c| c.aim > 0.9));
        g.yaw += 1.6;
        run(&mut g, 1.5);
        assert!(door(&g).is_none());
    }

    #[test]
    fn whoever_stands_in_front_of_the_gate_of_the_vault_and_looks_at_it_can_hack_it() {
        for (z, pitch) in [(-20.2, 0.), (-20.2, -0.3), (-18., 0.), (-16., 0.1), (-12., 0.1)] {
            let mut g = Game::new();
            g.menu = false;
            g.guards.truncate(1);
            g.b = body(V(0.4, 20.02, z));
            (g.yaw, g.pitch) = (0., pitch);
            run(&mut g, 0.3);
            assert!(matches!(g.doors[0].lock, Lock::Sealed) && g.doors[0].hold <= 0.);
            g.power(2);
            assert!(g.doors[0].hold > 0., "from {z}, looking {pitch}: {}", g.msg);
            // It glowed before, so that nobody has to guess.
            assert!(g.glimmer.others.iter().any(|(what, c)| *what == Catch::Door(0) && c.aim > 0.5), "no glow from {z}, looking {pitch}");
        }
        // Beside it, or with a wall in between, there is nothing to take.
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.cams.clear();
        g.b = body(V(0.4, 20.02, -18.));
        g.yaw = std::f32::consts::PI;
        run(&mut g, 0.3);
        g.power(2);
        assert!(g.doors[0].hold <= 0. && g.energy > 99., "{}", g.msg);
    }
}
