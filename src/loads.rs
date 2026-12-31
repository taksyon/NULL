//! Heavy things on long cables: cargo below a crane arm, scrap on an electromagnet,
//! a chandelier, and a cage of memories in the middle of the atrium.
//!
//! Each one is a pendulum. It sways when Impulse, an explosion or somebody landing on
//! it gives it a push, it carries whoever stands on it, and it knocks people over that
//! are in its way. It stays up only as long as something holds it: a cable can be cut
//! with the blade, a penetrator round or an explosion, and a magnet lets go as soon as
//! its power is gone. Then the load falls on whoever is below, and breaks.
//!
//! For everything else in the game a load is an ordinary solid that happens to move,
//! like a lift: people cannot see through it, and Glitch finds the top of it.
//! rigging.rs draws them.
use super::*;

/// What hangs there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Load {
    /// A pallet of crates under a net.
    Cargo,
    /// Pressed scrap, stuck to an electromagnet.
    Scrap,
    /// The big lamp in Voss's garden.
    Chandelier,
    /// Glass vials in a steel frame, lit from within.
    Vials,
}
/// One place where something hangs.
pub struct Rig {
    pub what: Load,
    /// Where the cable is fastened, and how long it is down to the top of the load.
    pub hook: V,
    pub long: f32,
    /// Half the size of the load.
    pub half: V,
    /// The circuit of the magnet, for loads that have one.
    pub magnet: Option<Circuit>,
}
pub static RIGS: [Rig; 4] = [
    // Beside the first bridge. The arm it hangs from stands on the bridge itself.
    Rig { what: Load::Cargo, hook: V(-3.4, 13.75, 2.5), long: 9.05, half: V(0.85, 0.7, 0.75), magnet: None },
    // Between the two generators, over the way the guard takes.
    Rig { what: Load::Scrap, hook: V(-6.6, -0.1, -41.4), long: 1.75, half: V(0.62, 0.62, 0.62), magnet: Some(Circuit::Station) },
    // Within reach of the beam across the garden.
    Rig { what: Load::Chandelier, hook: V(1.4, 24.6, -39.), long: 1.75, half: V(0.82, 0.42, 0.82), magnet: None },
    // Twelve metres down from the glass floor, in the middle of the atrium.
    Rig { what: Load::Vials, hook: V(4., 24.86, -48.), long: 11.9, half: V(0.8, 1., 0.8), magnet: None },
];

data! {
    enum Hold {
        /// Still up there.
        Hangs,
        /// On its way.
        Falls,
        /// In pieces.
        Down,
    }
}
data! {
    /// The state of one load.
    #[derive(Copy, Debug)]
    struct Sling {
        /// Its solid in `Game::w`.
        block: usize,
        hold: Hold,
        /// How far it hangs from the vertical (flat), and how fast it moves.
        off: V,
        v: V,
        /// The cable was cut. Otherwise the magnet is still on the end of it.
        cut: bool,
        /// Where the pieces lie.
        wreck: V,
    }
}

/// Gravity on a pendulum. Less than on people, who fall faster than they should
/// because it feels better: a slow swing looks heavy.
const PULL: f32 = 9.8;
/// How soon a swing dies down, per second.
const DRAG: f32 = 0.14;
/// Never further out than this share of the cable.
const WIDEST: f32 = 0.55;
/// Share of a push that something this heavy takes up.
const YIELD: f32 = 0.32;
/// And share of the speed of somebody who lands on it.
const TREAD: f32 = 0.24;
/// Metres per second from which it knocks people over.
const KNOCK: f32 = 2.2;
/// How far a load coming down is heard.
const DIN: f32 = 24.;
/// A cable cannot be missed by this much. For shots it grows with the distance.
const SLACK: f32 = 0.1;
/// Reach of the blade.
const BLADE: f32 = 2.7;

/// The floodlight that shines on the cargo.
pub const FLOOD: V = V(-2.62, 7.2, 5.0);

/// The solids. They are added to the level at rest, straight below their hooks.
pub fn build(l: &mut Level) {
    for rig in &RIGS {
        let mid = rig.rest();
        let index = l.solid(Kind::Lift, mid - rig.half, mid + rig.half);
        l.slung.push(index);
        if rig.what == Load::Chandelier {
            // It would shade its own light, so the light sits right below it.
            l.lamps.push(Lamp {
                p: mid - Y * (rig.half.1 + 0.12),
                color: 0xffd9a0,
                reach: 7.5,
                power: 0.62,
                circuit: Circuit::Garden,
                min: V(-18.15, 19.7, -46.15),
                max: V(18.15, 24.8, -33.85),
                form: Form::Glow,
                flicker: 0.,
            });
        }
    }
    // The arm on the bridge, and a floodlight on the platform next to the cargo, so that
    // it catches the eye from the street. It leaves little for the ground.
    let hook = RIGS[0].hook;
    l.lamps.push(Lamp {
        p: FLOOD - X * 0.3,
        color: 0xffc58a,
        reach: 7.,
        power: 0.85,
        circuit: Circuit::Street,
        min: hook - V(4.6, 14.2, 3.6),
        max: hook + V(5.4, 0.6, 5.5),
        form: Form::Glow,
        flicker: 0.,
    });
    l.solid(Kind::Fitting, V(hook.0 - 0.1, 12., 1.2), V(hook.0 + 0.1, 13.95, 1.4));
}
/// How they hang when a mission begins.
pub fn hang(l: &Level) -> Vec<Sling> {
    let new = |&block: &usize| Sling { block, hold: Hold::Hangs, off: O, v: O, cut: false, wreck: O };
    l.slung.iter().map(new).collect()
}

impl Rig {
    /// Length of the pendulum: from the hook to the middle of the load.
    fn arm(&self) -> f32 {
        self.long + self.half.1
    }
    /// The middle of the load when it hangs `off` metres to one side.
    fn at(&self, off: V) -> V {
        self.hook + off - Y * (self.arm().powi(2) - off.dot(off)).sqrt()
    }
    pub fn rest(&self) -> V {
        self.at(O)
    }
}

/// Shortest distance between a ray of length `reach` and the line from `a` to `b`, and
/// how far along the ray that is.
fn gap(e: V, d: V, reach: f32, a: V, b: V) -> (f32, f32) {
    let ab = b - a;
    let r = e - a;
    let (long, along, lean) = (ab.dot(ab), ab.dot(r), ab.dot(d));
    let flat = long - lean * lean;
    // Closest point on the endless ray, unless the two run side by side.
    let t = if flat > 1e-5 { (lean * along - r.dot(d) * long) / flat } else { 0. };
    let s = ((t.clamp(0., reach) * lean + along) / long.max(1e-6)).clamp(0., 1.);
    let q = a + ab * s;
    let t = (q - e).dot(d).clamp(0., reach);
    ((e + d * t - q).len(), t)
}

impl Game {
    /// Both ends of a cable that still holds something.
    pub fn cable(&self, n: usize) -> Option<(V, V)> {
        let s = self.slings.get(n).filter(|s| s.hold == Hold::Hangs)?;
        let b = self.w[s.block];
        Some((RIGS[n].hook, V(b.p.0, b.top(), b.p.2)))
    }
    /// The cable a ray comes past within `slack`, and how far away that is.
    fn grazed(&self, e: V, d: V, reach: f32, slack: impl Fn(f32) -> f32) -> Option<(usize, f32)> {
        let near = |n: usize| {
            let (a, b) = self.cable(n)?;
            let (miss, t) = gap(e, d, reach, a, b);
            (miss < slack(t)).then_some((n, t))
        };
        (0..self.slings.len()).filter_map(near).min_by(|a, b| a.1.total_cmp(&b.1))
    }
    /// An attack goes along this ray. Cuts the cable it meets.
    pub fn sever(&mut self, e: V, d: V, t: f32, blade: bool) {
        let slack = |far: f32| if blade { 0.4 } else { SLACK + far * 0.004 };
        let sharp = blade || self.round == 0;
        if let Some((n, _)) = self.grazed(e, d, t, slack).filter(|_| sharp) {
            self.let_go(n, true);
        }
    }
    /// Is the player aiming at a cable? True if the blade reaches it, false if it takes
    /// a round from the launcher.
    pub fn tempting(&self) -> Option<bool> {
        let (e, d) = (self.eye(), self.shot());
        // First without looking for walls, which is a lot more work.
        self.grazed(e, d, 45., |far| SLACK + far * 0.004)?;
        let free = wall(&self.w, e, d).min(45.);
        let (_, far) = self.grazed(e, d, free, |far| SLACK + far * 0.004)?;
        if far < BLADE {
            return Some(true);
        }
        (self.round == 0 && self.ammo[0] > 0).then_some(false)
    }
    /// Everything that throws people about also moves the loads. `kick` gives the
    /// velocity for something at a point, `reach` is how far from the middle of an
    /// explosion cables break.
    pub fn buffet(&mut self, p: V, reach: f32, kick: impl Fn(V) -> V) {
        for n in 0..self.slings.len() {
            let Some((a, b)) = self.cable(n) else { continue };
            let rest = b - a;
            let s = ((p - a).dot(rest) / rest.dot(rest)).clamp(0., 1.);
            if (a + rest * s - p).len() < reach {
                self.let_go(n, true);
                continue;
            }
            // The side of the load that faces the blow, because the load itself would
            // be in the way of its middle. `kick` looks 0.8 m above the point.
            let to = self.w[self.slings[n].block].p - p;
            let face = p + to.unit() * (self.w[self.slings[n].block].ray(p, to.unit()) - 0.05);
            let push = kick(face - Y * 0.8).flat() * YIELD;
            self.slings[n].v = self.slings[n].v + push;
        }
    }
    /// An electromagnetic pulse at `p`.
    pub fn demagnetise(&mut self, p: V, reach: f32) {
        for n in 0..self.slings.len() {
            if let Some((_, b)) = self.cable(n).filter(|_| RIGS[n].magnet.is_some()) {
                if (b - p).len() < reach {
                    self.let_go(n, false);
                }
            }
        }
    }
    /// Which load does this body stand on?
    fn aboard(&self, b: &Body, half: V) -> Option<usize> {
        (0..self.slings.len()).find(|&n| {
            let s = self.w[self.slings[n].block];
            self.slings[n].hold == Hold::Hangs
                && (b.p.1 - s.top()).abs() < 0.12
                && (b.p.0 - s.p.0).abs() < s.h.0 + half.0
                && (b.p.2 - s.p.2).abs() < s.h.2 + half.2
        })
    }
    /// The player moved from `before` to where they are now. Landing on a load pushes it
    /// along, walking pushes it back, and jumping off takes its speed along.
    pub fn weigh(&mut self, before: Body) {
        let half = self.stance();
        if let Some(n) = self.aboard(&self.b, half).filter(|_| self.b.ground) {
            let gain = if before.ground { (before.v - self.b.v).flat() * 0.08 } else { before.v.flat() * TREAD };
            self.slings[n].v = self.slings[n].v + gain;
        } else if let Some(n) = self.aboard(&before, half).filter(|_| before.ground && !self.b.ground) {
            self.b.v = self.b.v + self.slings[n].v;
        }
    }

    // --- every step ---------------------------------------------------------

    pub fn loads(&mut self, dt: f32) {
        for n in 0..self.slings.len() {
            match self.slings[n].hold {
                Hold::Hangs if RIGS[n].magnet.is_some_and(|c| !self.live(c)) => self.let_go(n, false),
                Hold::Hangs => self.sway(n, dt),
                Hold::Falls => self.plunge(n, dt),
                Hold::Down => {}
            }
        }
    }

    /// The bodies a load can meet: the player, everybody else, and the crates.
    fn flesh(&mut self, k: usize) -> (&mut Body, V) {
        let people = self.guards.len();
        match k {
            0 => {
                let half = self.stance();
                (&mut self.b, half)
            }
            k if k <= people => {
                let g = &mut self.guards[k - 1];
                let half = g.size();
                (&mut g.b, half)
            }
            k => (&mut self.boxes[k - 1 - people], BOX),
        }
    }

    fn sway(&mut self, n: usize, dt: f32) {
        let rig = &RIGS[n];
        let Sling { block, off, v, .. } = self.slings[n];
        // Out in the storm it never hangs quite still.
        let wind = match self.zone_at(rig.hook).map_or(1., |z| z.open) {
            open if open > 0.5 => V((self.clock * 0.47).sin() * 0.11, 0., (self.clock * 0.61 + 1.).sin() * 0.06),
            _ => O,
        };
        if wind == O && off.len() < 0.004 && v.len() < 0.01 {
            return;
        }
        let outward = off.dot(v) > 0.;
        let mut v = (v + (wind - off * (PULL / rig.arm())) * dt) * (1. - dt * DRAG);
        let mut to = off + v * dt;
        if to.len() > rig.arm() * WIDEST {
            to = to.unit() * (rig.arm() * WIDEST);
            v = v - to.unit() * v.dot(to.unit()).max(0.);
        }
        let old = self.w[block];
        let new = Block { p: rig.at(to), ..old };
        let moved = new.p - old.p;
        let speed = v.len();

        // Against the scenery: panes break, everything else throws it back.
        if let Some(i) = (0..self.w.len()).find(|&i| i != block && self.w[i].overlaps(new)) {
            if self.w[i].kind == Kind::Glass && speed > 2.5 {
                self.shatter(i, shards::Blow::on(&self.w[i], new.p, v, old.h.1));
                self.slings[n].v = v * 0.7;
                return;
            }
            self.slings[n].v = v * -0.35;
            if speed > 0.7 {
                let at = old.p + v.unit() * old.h.0;
                self.sounds.push(Cue::Crash(at, (speed / 9.).min(0.6)));
                self.noise.push((at, (speed * 3.5).min(16.)));
            }
            return;
        }
        // Against people: whoever stands on it comes along, all others are pushed
        // out of the way. If they cannot give way, the load stops.
        let all = 1 + self.guards.len() + self.boxes.len();
        let mut pushed = Vec::new();
        for k in 0..all {
            let (b, half) = self.flesh(k);
            let (b, half) = (*b, half);
            let above = (b.p.1 - old.top()).abs() < 0.12 && (b.p.0 - old.p.0).abs() < old.h.0 + half.0 && (b.p.2 - old.p.2).abs() < old.h.2 + half.2;
            let free = |p: V| !self.w.iter().enumerate().any(|(i, s)| i != block && s.overlaps(bounds(p, half)));
            if above {
                let whole = b.p + moved;
                pushed.push((k, if free(whole) { whole } else { b.p + Y * moved.1 }, false));
            } else if bounds(b.p, half).overlaps(new) {
                let axis = if v.0.abs() * half.2 > v.2.abs() * half.0 { X } else { Z };
                let side = v.dot(axis).signum();
                let flush = b.p + axis * ((new.p - b.p).dot(axis) + side * (new.h + half).dot(axis) + side * 0.001);
                if !free(flush) {
                    self.slings[n].v = v * -0.25;
                    return;
                }
                pushed.push((k, flush, true));
            }
        }
        for (k, p, shoved) in pushed {
            let (b, _) = self.flesh(k);
            b.p = p;
            if shoved {
                b.v = V(v.0 * 1.15, b.v.1 + if speed > KNOCK { 2.2 } else { 0. }, v.2 * 1.15);
                b.ground &= speed <= KNOCK;
                self.bump(k, speed, v);
            }
        }
        self.slings[n].off = to;
        self.slings[n].v = v;
        self.w[block].p = new.p;
        // The cable complains at the end of every swing.
        if outward && to.dot(v) <= 0. && to.len() > 0.24 {
            self.sounds.push(Cue::Creak(rig.hook + (new.p - rig.hook) * 0.35));
            self.noise.push((rig.hook, 3.));
        }
    }
    /// A load knocks into somebody.
    fn bump(&mut self, k: usize, speed: f32, v: V) {
        if speed < KNOCK {
            return;
        }
        if k == 0 {
            self.wounded((speed - KNOCK) * 9., None);
        } else if k <= self.guards.len() && self.guards[k - 1].hp > 0 {
            let i = k - 1;
            self.guards[i].stun = self.guards[i].stun.max(1.6);
            let at = self.guards[i].b.p + Y;
            self.sounds.push(Cue::Slam(at, (speed / 7.).min(1.)));
            self.noise.push((at, 6.));
            self.strike(i, (speed > 3.6) as i32, v * 1.2 + Y * 2.4, false);
        }
    }

    /// Nothing holds it any more. `cut` tells whether the cable itself is gone.
    pub fn let_go(&mut self, n: usize, cut: bool) {
        let rig = &RIGS[n];
        let s = &mut self.slings[n];
        // Along the arc: sideways, and up or down with it.
        let fall = s.off.dot(s.v) / (rig.arm().powi(2) - s.off.dot(s.off)).sqrt();
        (s.hold, s.cut, s.v) = (Hold::Falls, cut, s.v + Y * fall);
        let top = self.w[s.block].p + Y * rig.half.1;
        self.sounds.push(if cut { Cue::Snap(top) } else { Cue::Breaker(top, false) });
        self.noise.push((top, 5.));
        for i in 0..10 {
            let a = i as f32 * 2.4;
            self.fx.push((top, V(a.sin(), (a * 1.7).cos() + 0.4, a.cos()) * 2.4, 0.3, 0xffd08a));
        }
        // A lamp that falls goes out.
        if let Some(k) = level().lamps.iter().position(|l| l.form == Form::Glow && (l.p - rig.rest()).len() < rig.half.1 + 0.3) {
            self.dark[k] = true;
        }
    }

    fn plunge(&mut self, n: usize, dt: f32) {
        let block = self.slings[n].block;
        self.slings[n].v.1 -= 22. * dt;
        let v = self.slings[n].v;
        let new = Block { p: self.w[block].p + v * dt, ..self.w[block] };
        // It does not stop for people. Those on top of it are none of its business.
        for i in 0..self.guards.len() {
            let g = &self.guards[i];
            if g.hp > 0 && g.b.p.1 < new.p.1 && bounds(g.b.p, g.size()).overlaps(new) {
                self.crush(i, v);
            }
        }
        if let Some(i) = (0..self.w.len()).find(|&i| i != block && self.w[i].overlaps(new)) {
            if self.w[i].kind == Kind::Glass {
                self.shatter(i, shards::Blow::on(&self.w[i], new.p, v * 0.8, new.h.0));
                self.slings[n].v = v * 0.8;
                return;
            }
            // Down on top of it, or against the side of something on the way: then it
            // only loses its swing.
            let under = self.w[i];
            let flat = V(v.0, 0., v.2) * dt;
            if flat != O && !under.overlaps(Block { p: new.p - flat, ..new }) {
                self.slings[n].v = Y * v.1 - v.flat() * 0.2;
                return;
            }
            return self.wreck(n, V(new.p.0, under.top(), new.p.2));
        }
        self.w[block].p = new.p;
        if new.p.1 < -16. {
            self.w[block] = Block::GONE;
            self.slings[n].hold = Hold::Down;
            self.slings[n].wreck = new.p;
        }
    }
    fn crush(&mut self, i: usize, v: V) {
        self.strike(i, 99, v.flat() * 0.5 + Y * -1., false);
        self.say(match (self.guards[i].boss, self.guards[i].civilian()) {
            (true, _) => "VOSS CRUSHED   /   REACH EXTRACTION",
            (_, true) => "CIVILIAN CRUSHED",
            _ => "CRUSHED",
        });
    }
    /// It has arrived.
    fn wreck(&mut self, n: usize, at: V) {
        let rig = &RIGS[n];
        self.w[self.slings[n].block] = Block::GONE;
        (self.slings[n].hold, self.slings[n].wreck) = (Hold::Down, at);
        // Who was below it, and who stood too close.
        let miss = |p: V| {
            let d = (p - at).flat().abs() - rig.half;
            V(d.0.max(0.), if (p.1 - at.1).abs() < 1.2 { 0. } else { 99. }, d.2.max(0.)).len()
        };
        for i in 0..self.guards.len() {
            let (far, away) = (miss(self.guards[i].b.p), (self.guards[i].b.p - at).flat().unit());
            if self.guards[i].hp <= 0 {
                continue;
            }
            if far < 0.35 {
                self.crush(i, O);
            } else if far < 1.7 {
                self.guards[i].stun = self.guards[i].stun.max(2.4);
                self.strike(i, 1, away * 4. + Y * 3., false);
            }
        }
        let (far, away) = (miss(self.b.p), (self.b.p - at).flat().unit());
        if far < 1.7 {
            self.wounded(if far < 0.35 { 70. } else { 14. }, None);
            self.b.v = self.b.v + away * 6. + Y * 3.;
        }
        for b in self.boxes.iter_mut().filter(|b| miss(b.p) < 1.2) {
            b.v = b.v + (b.p - at).flat().unit() * 5. + Y * 3.;
        }
        self.sounds.push(Cue::Crash(at + Y * 0.3, 1.));
        self.sounds.push(Cue::Wreck(at + Y * 0.4, rig.what));
        self.noise.push((at, DIN));
        self.shock(at + Y * 0.4, O, shock::Blow::Thud);
        self.jolt(at + Y * 0.5, 1.6);
        let shard = match rig.what {
            Load::Cargo => 0xc49a5c,
            Load::Scrap => 0xffb060,
            Load::Chandelier => 0xffe4b0,
            Load::Vials => 0x8fe6ff,
        };
        for i in 0..44 {
            let a = i as f32 * 2.4;
            let v = V(a.sin(), 0.35 + (a * 1.7).cos().abs(), a.cos()) * (3. + 3. * (a * 3.1).sin().abs());
            self.fx.push((at + Y * 0.2, v, 0.45, shard));
        }
        // What was inside.
        let inside: &[Item] = match rig.what {
            Load::Cargo => &[Item::Ammo, Item::Supplies],
            Load::Vials => &[Item::Shard],
            _ => &[],
        };
        for (k, item) in inside.iter().enumerate() {
            let side = V(0.5 - k as f32, 0., 0.35);
            self.loot.push(Loot { p: at + side + Y * 0.02, item: *item, id: 0 });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::run;

    /// A game with nobody in it but the player, who stands out of the way.
    fn empty() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.no_radio();
        for who in &mut g.guards {
            who.hp = 0;
            who.b.p = V(-38., 0., -38.);
        }
        g.loot.clear();
        g
    }
    fn index(what: Load) -> usize {
        RIGS.iter().position(|r| r.what == what).unwrap()
    }
    /// Let the player look at a point.
    fn look(g: &mut Game, at: V) {
        let d = (at - g.eye()).unit();
        g.yaw = d.0.atan2(-d.2);
        g.pitch = d.1.asin();
    }

    #[test]
    fn they_hang_clear_of_everything_and_above_heads() {
        let g = empty();
        let l = level();
        for (rig, s) in RIGS.iter().zip(&g.slings) {
            let me = Block { h: rig.half + V(0.15, 0.15, 0.15), ..g.w[s.block] };
            for (i, b) in l.w.iter().enumerate() {
                assert!(i == s.block || !b.overlaps(me), "{:?} touches {b:?}", rig.what);
            }
            // The cable goes through nothing on its way up.
            let up = wall(l.built(), V(rig.hook.0, me.p.1 + rig.half.1 + 0.01, rig.hook.2), Y);
            assert!(up > rig.long - 0.1, "{:?}: only {up} m of cable are free", rig.what);
            // Whoever walks below fits, and somebody does walk below.
            let floor = wall(&l.w, me.p - Y * (rig.half.1 + 0.02), Y * -1.);
            assert!(floor > 1.95, "{:?} hangs {floor} m above the floor", rig.what);
            let under = |p: V| (p - rig.hook).flat().len() < 0.5 && rig.hook.1 - p.1 < 26. && p.1 < rig.hook.1;
            assert!(l.cast.iter().any(|c| c.route.iter().any(|p| under(p.p))), "nobody ever stands below {:?}", rig.what);
        }
    }

    #[test]
    fn a_swing_carries_people_and_comes_to_rest() {
        let mut g = empty();
        let n = index(Load::Vials);
        let block = g.slings[n].block;
        // Someone jumps onto it from the gallery, at a run.
        g.b.p = V(4.6, g.w[block].top() + 0.3, -48.);
        g.b.v = V(-6., -1., 0.);
        let mut widest = 0f32;
        for _ in 0..240 {
            run(&mut g, 1. / 120.);
            let top = g.w[block].top();
            widest = widest.max(g.slings[n].off.len());
            assert!((g.b.p.1 - top).abs() < 0.35, "the rider is at {}, the load at {top}", g.b.p.1);
        }
        assert!(widest > 0.4, "it only moved {widest} m");
        g.b.p = V(-38., 0., -38.);
        g.slings[n].v = V(3., 0., 1.);
        for _ in 0..120 * 60 {
            g.loads(1. / 120.);
            let long = (g.w[block].p - RIGS[n].hook).len();
            assert!((long - RIGS[n].arm()).abs() < 0.01, "the cable is {long} m long");
        }
        assert!(g.slings[n].off.len() < 0.05, "still swinging: {:?}", g.slings[n]);
    }

    #[test]
    fn a_shot_cuts_the_cable_and_the_load_finds_who_is_below() {
        let mut g = empty();
        let n = index(Load::Cargo);
        g.guards[1].hp = 4;
        g.guards[1].b = body(RIGS[n].hook.flat());
        g.guards[1].stun = 9.;
        run(&mut g, 0.1);
        let (a, b) = g.cable(n).unwrap();
        look(&mut g, a + (b - a) * 0.5);
        assert_eq!(g.tempting(), Some(false));
        g.attack(false);
        assert_eq!(g.slings[n].hold, Hold::Falls);
        run(&mut g, 1.2);
        assert_eq!(g.slings[n].hold, Hold::Down);
        assert!(g.guards[1].hp <= 0, "missed: {:?}", g.guards[1].b.p);
        assert_eq!(g.loot.len(), 2);
        assert!(g.slings[n].wreck.1.abs() < 0.01);
        // Any other round leaves the cable alone.
        let mut g = empty();
        g.round = 1;
        g.ammo[1] = 3;
        let (a, b) = g.cable(n).unwrap();
        look(&mut g, a + (b - a) * 0.5);
        g.attack(false);
        assert_eq!(g.slings[n].hold, Hold::Hangs);
    }

    /// The reach of a cut from above begins 0.9 m farther down, and for somebody closer
    /// than that it used to come out below zero.
    #[test]
    fn a_cut_while_falling_right_onto_somebody_does_not_stop_the_game() {
        let mut g = empty();
        g.guards[1].hp = 4;
        g.guards[1].b = body(V(0., 0.6, 12.));
        g.b = body(V(0., 0.3, 12.4));
        g.b.v = Y * -5.;
        look(&mut g, V(0., 1.5, 12.));
        g.attack(true);
        assert!(g.guards[1].hp <= 0);
    }

    #[test]
    fn a_magnet_needs_power() {
        let n = index(Load::Scrap);
        for how in 0..2 {
            let mut g = empty();
            run(&mut g, 0.5);
            assert_eq!(g.slings[n].hold, Hold::Hangs);
            match how {
                0 => g.generator = false,
                _ => g.demagnetise(RIGS[n].rest() + X * 3., 7.),
            }
            run(&mut g, 1.);
            assert_eq!(g.slings[n].hold, Hold::Down);
            assert!((g.slings[n].wreck.1 - UNDER).abs() < 0.01 && !g.slings[n].cut);
        }
    }

    #[test]
    fn voss_dies_below_his_own_chandelier() {
        let mut g = empty();
        let n = index(Load::Chandelier);
        g.guards[0].hp = 9;
        g.guards[0].b = body(V(1.4, 20., -39.));
        // Crouched on the beam, the blade reaches the chain.
        g.b.p = V(0., 23.03, -39.2);
        (g.crouch, g.low) = (true, 1.);
        let (a, b) = g.cable(n).unwrap();
        look(&mut g, a + (b - a) * 0.6);
        assert_eq!(g.tempting(), Some(true));
        let lit = level().lamps.iter().position(|l| l.form == Form::Glow && (l.p - RIGS[n].rest()).len() < 0.7).unwrap();
        assert!(g.lit(lit));
        g.attack(true);
        run(&mut g, 1.);
        assert!(!g.lit(lit));
        assert_eq!(g.fate, Fate::Killed);
        assert_eq!(g.slings[n].hold, Hold::Down);
    }

    #[test]
    fn impulse_and_explosions_move_them() {
        let mut g = empty();
        let n = index(Load::Vials);
        // From the gallery, straight at it.
        g.b.p = V(7., 10., -48.);
        look(&mut g, RIGS[n].rest());
        g.blast(g.eye(), true);
        assert!(g.slings[n].v.0 < -2., "it moves at {:?}", g.slings[n].v);
        // Somebody in its way gets knocked down.
        run(&mut g, 0.4);
        assert!(g.slings[n].off.0 < -0.5);
        // An explosion near the cable breaks it.
        let (a, b) = g.cable(n).unwrap();
        g.explode((a + b) * 0.5 + X * 1.5, 5.);
        assert_eq!(g.slings[n].hold, Hold::Falls);
        run(&mut g, 2.);
        assert_eq!(g.slings[n].hold, Hold::Down);
    }
}
