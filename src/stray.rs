//! What becomes of a claw of the grapple that has missed: it falls, and holds on to what it lands on.
//!
//! A shot at the sky used to come straight back. Now the drum brakes the line, the claw
//! jerks at its end, swings back a little, and falls. The first thing that carries it, it
//! takes: a roof, a railing, the street, a crate, somebody's shoulders. Then the ordinary
//! rules of the line go on (grapple.rs).
//!
//! * On walls it bounces off and falls on, except just below an edge, where the fingers
//!   reach over it. Panes break if it is fast, and otherwise it only knocks at them.
//! * The line lies over whatever it falls across. Each such corner is a [`Bend`], and the
//!   pull goes from bend to bend. It never goes through a wall, and where a roof lies on
//!   the way, the ride ends up there.
//! * Nothing below, or nothing that holds: it comes home, and the round with it. So it
//!   does with CROUCH, or with another FIRE.
//!
//! All of this is computed from the state alone, without any chance in it. That is why
//! [`Game::foresee`] can let a claw fall before the shot, by the same steps, and the sign
//! beside the crosshair can say where it is going to land.
use super::*;
use crate::audio::Cue;
use crate::grapple::{stuff, Catch, Edge, Grapple, Phase, Prospect, Stuff, CLOSE, LINE, PACE};

/// Metres it flies before the drum begins to brake, if nothing is ahead.
const RUN: f32 = 19.;
/// How hard the drum brakes, in metres per second squared, and how fast the claw swings
/// back from the end of the line.
const DRUM: f32 = 255.;
const RECOIL: f32 = 5.5;
/// The weight of the claw, and what the air and the line behind it cost.
const WEIGHT: f32 = 19.;
const AIR: f32 = 0.22;
/// Slower than this it does not break a pane.
const GENTLE: f32 = 7.;
/// Just below an edge the fingers reach over it.
const REACH: f32 = 0.24;
/// After so many seconds it has to come home, whatever happens, and after so many of
/// hanging still.
const PATIENCE: f32 = 6.;
const STILL: f32 = 0.45;
/// Steps between two looks at what the line lies on, and the most corners it takes.
const LAYS: u32 = 8;
const MOST: usize = 7;
/// The line lies this far off the edge.
const OFF: f32 = 0.03;
/// Deeper than this nobody can follow (`tick` in game.rs ends the mission there).
const DEEP: f32 = -11.;

data! {
    /// A corner that the line lies on.
    #[derive(Copy, Debug)]
    struct Bend {
        at: V,
        /// Away from the wall below it, and whether it is an edge on top of something.
        out: V,
        top: bool,
        block: usize,
    }
}
data! {
    #[derive(Debug, Default)]
    struct Stray {
        /// How fast it falls, and metres of line off the drum.
        v: V,
        paid: f32,
        /// The line has been at its end.
        spent: bool,
        /// Seconds that it has been lying where it fell, or hanging still.
        lies: f32,
        still: f32,
        /// What it lies on, and which way that looks.
        on: usize,
        normal: V,
        step: u32,
        /// Seconds since it last knocked against something, for the picture and the ears.
        knock: f32,
        /// Where it is going to land, as far as could be told at the shot, for the sign.
        goal: Option<V>,
        /// Where the line is bent, from the hand on.
        bends: Vec<Bend>,
    }
}
/// What happened to it in one step.
#[derive(Clone, Copy, Debug)]
pub enum Met {
    Air,
    /// The end of the line.
    End,
    /// A pane that is broken now, and where.
    Pane(usize, V),
    /// Something that does not hold: where, which way it looks, what, and how hard.
    Knock(V, V, usize, f32),
    Land(V, V, usize),
    Who(V, usize),
}

fn within(b: &Block, p: V) -> bool {
    let d = p - b.p;
    d.0.abs() < b.h.0 && d.1.abs() < b.h.1 && d.2.abs() < b.h.2
}
/// The first solid between two points. Panes do not count, nor does what one of the points
/// is inside of.
fn between(a: V, b: V, w: &[(usize, Block)]) -> Option<(usize, Block)> {
    let d = b - a;
    let (long, u) = (d.len(), d.unit());
    if long < 0.1 {
        return None;
    }
    let from = a + u * 0.03;
    // Most solids are nowhere near. To see that is much cheaper than to follow the ray.
    let (mid, half) = (a.mix(b, 0.5), d.abs() * 0.5 + V(0.01, 0.01, 0.01));
    let near = |s: &Block| {
        let far = (s.p - mid).abs();
        far.0 <= s.h.0 + half.0 && far.1 <= s.h.1 + half.1 && far.2 <= s.h.2 + half.2
    };
    w.iter()
        .filter(|(_, s)| s.kind != Kind::Glass && near(s))
        .map(|s| (s.1.ray(from, u), s))
        .filter(|(t, _)| *t > 0. && *t < long - 0.08)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, s)| *s)
}
/// The edge of a solid that a line from `a` to `b` lies on: the shortest way around.
fn corner(a: V, b: V, (block, s): (usize, Block), bends: &[Bend], w: &[(usize, Block)]) -> Option<Bend> {
    let mut best: Option<(f32, Bend)> = None;
    for (along, m, n) in [(X, Y, Z), (Z, Y, X), (Y, X, Z)] {
        for (i, j) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
            let (up, out) = (m * i, n * j);
            let base = s.p + up * (s.h.dot(m) + OFF) + out * (s.h.dot(n) + OFF);
            let long = |x: f32| (base + along * x - a).len() + (b - base - along * x).len();
            let (mut low, mut high) = (-s.h.dot(along), s.h.dot(along));
            for _ in 0..16 {
                let third = (high - low) / 3.;
                if long(low + third) < long(high - third) { high = high - third } else { low = low + third }
            }
            let x = (low + high) * 0.5;
            let at = base + along * x;
            // It lies on that one already. Back to it would be a knot.
            if (at - a).len() < 0.05 || (at - b).len() < 0.05 || bends.iter().any(|b| (b.at - at).len() < 0.08) {
                continue;
            }
            let top = along != Y && i > 0.;
            // A rope lies on things. Along the underside it only goes if there is no other way.
            let mut cost = long(x) + if along != Y && i < 0. { 4. } else { 0. };
            if best.as_ref().is_some_and(|k| k.0 <= cost) || w.iter().any(|(_, o)| within(o, at)) {
                continue;
            }
            if between(a, at, w).is_some() {
                cost += 9.;
            }
            if best.as_ref().is_none_or(|k| cost < k.0) {
                best = Some((cost, Bend { at, out: if along == Y { (up + out).unit() } else { out }, top, block }));
            }
        }
    }
    best.map(|b| b.1)
}
/// Solids near a point, with their number.
fn around(w: &[Block], p: V, reach: f32) -> Vec<(usize, Block)> {
    let zone = Block { p, h: V(reach, reach, reach), kind: Kind::Body };
    w.iter().enumerate().filter(|(_, b)| b.overlaps(zone)).map(|(i, b)| (i, *b)).collect()
}

impl Stray {
    /// Is it time to brake, with so much line out and the next thing so far ahead?
    pub fn begins(out: f32, ahead: f32) -> bool {
        out >= LINE || out >= RUN && ahead > LINE - out + 1.
    }
    /// Off it goes: at full speed into the air, or thrown back by something smooth.
    pub fn new(way: V, off: Option<V>, out: f32) -> Self {
        let v = way * PACE;
        let v = match off {
            Some(n) => (v - n * v.dot(n)) * 0.06 + n * 4.5,
            None => v,
        };
        Stray { v, paid: out, knock: 9., ..Stray::default() }
    }
    /// From the hand to the last corner, and that corner.
    fn used(&self, hand: V) -> (f32, V) {
        self.bends.iter().fold((0., hand), |(long, from), b| (long + (b.at - from).len(), b.at))
    }
    /// The whole way of the line from the hand to the claw.
    pub fn length(&self, hand: V, tip: V) -> f32 {
        let (used, from) = self.used(hand);
        used + (tip - from).len()
    }

    /// One step of falling.
    pub fn fall(&mut self, tip: &mut V, hand: V, w: &[(usize, Block)], people: &[(usize, Block)], dt: f32) -> Met {
        self.step += 1;
        self.knock += dt;
        let (used, from) = self.used(hand);
        let to = *tip - from;
        let (far, u) = (to.len(), to.unit());
        self.v = (self.v - Y * (WEIGHT * dt)) * (1. - AIR * dt);
        // The drum lets the line run only as fast as it can still be stopped.
        let left = LINE - used - far;
        let along = self.v.dot(u);
        let most = (2. * DRUM * left.max(0.)).sqrt();
        let mut met = Met::Air;
        if along > most {
            self.v = self.v - u * (along - most);
        }
        if left < 0.12 && !self.spent {
            (self.spent, met) = (true, Met::End);
            self.v = self.v - u * (self.v.dot(u) + RECOIL);
        }
        if left < 0. {
            *tip = *tip - u * (-left).min(20. * dt);
        }
        // What is off the drum hangs between hand and claw. Only a little of it goes back.
        self.paid = (self.paid - 2.5 * dt).max(used + far).min(LINE.max(used + far));
        self.still = if self.v.len() < 3. && left < 1.5 { self.still + dt } else { 0. };

        let (reach, way) = (self.v.len() * dt, self.v.unit());
        let first = |list: &[(usize, Block)]| {
            list.iter().map(|&(i, b)| (b.ray(*tip, way), i, b)).filter(|h| h.0 <= reach).min_by(|a, b| a.0.total_cmp(&b.0))
        };
        let solid = first(w);
        if let Some((t, i, _)) = first(people).filter(|p| solid.is_none_or(|s| p.0 < s.0)) {
            *tip = *tip + way * t;
            return Met::Who(*tip, i);
        }
        let Some((t, i, b)) = solid else {
            *tip = *tip + way * reach;
            return met;
        };
        let at = *tip + way * t;
        let n = b.face(at, way);
        if b.kind == Kind::Glass && reach > GENTLE * dt {
            *tip = at;
            self.v = self.v * 0.75;
            return Met::Pane(i, at);
        }
        *tip = at + n * 0.012;
        let thin = b.h.0.min(b.h.2) < 0.09 && matches!(b.kind, Kind::Rail | Kind::Pipe | Kind::Beam | Kind::Tray);
        let holds = !matches!(b.kind, Kind::Glass | Kind::City);
        if holds && (n.1 > 0.5 || n.1 > -0.5 && (b.top() - at.1 < REACH || thin)) || !holds && n.1 > 0.5 {
            (self.on, self.normal) = (i, n);
            return Met::Land(at, n, i);
        }
        let hard = -self.v.dot(n);
        self.v = (self.v + n * hard) * 0.72 + n * (hard * 0.27).max(0.5);
        self.knock = 0.;
        Met::Knock(at, n, i, hard)
    }

    /// Lay the line over what is between hand and claw. False if there is no way around.
    pub fn lay(&mut self, hand: V, tip: V, w: &[(usize, Block)]) -> bool {
        // A new corner can show the next one. But a round that has changed nothing would only
        // be repeated, and that was most of the work where the line cannot get around at all.
        for _ in 0..3 {
            let before = self.bends.clone();
            if self.lay_once(hand, tip, w) {
                return true;
            }
            if before.len() == self.bends.len() && before.iter().zip(&self.bends).all(|(a, b)| a.at == b.at && a.block == b.block) {
                break;
            }
        }
        false
    }
    fn lay_once(&mut self, hand: V, tip: V, w: &[(usize, Block)]) -> bool {
        let ends = |bends: &[Bend], i: usize| {
            let from = i.checked_sub(1).map_or(hand, |k| bends[k].at);
            (from, bends.get(i).map_or(tip, |b| b.at))
        };
        // Where the way is straight again, it lifts off.
        let mut i = 0;
        while i < self.bends.len() {
            let (from, to) = (ends(&self.bends, i).0, ends(&self.bends, i + 1).1);
            if between(from, to, w).is_none() {
                self.bends.remove(i);
            } else {
                i += 1;
            }
        }
        // Twice around the same corner is a knot, not a way.
        let mut i = 0;
        while i < self.bends.len() {
            let at = self.bends[i].at;
            if let Some(k) = (i + 1..self.bends.len()).rev().find(|&k| (self.bends[k].at - at).len() < 0.2) {
                self.bends.drain(i + 1..=k);
            }
            i += 1;
        }
        let (mut i, mut clear) = (0, true);
        while i <= self.bends.len() {
            let (from, to) = ends(&self.bends, i);
            if let Some(hit) = between(from, to, w) {
                match corner(from, to, hit, &self.bends, w).filter(|_| self.bends.len() < MOST) {
                    Some(b) if (b.at - from).len() > 0.05 && (b.at - to).len() > 0.05 => {
                        clear &= between(from, b.at, w).is_none();
                        self.bends.insert(i, b);
                    }
                    _ => clear = false,
                }
            }
            i += 1;
        }
        clear
    }
}

impl Grapple {
    /// The point that the line runs to from the hand: the claw, or the first corner.
    pub fn hold(&self) -> V {
        self.stray.bends.first().map_or(self.tip, |b| b.at)
    }
}

impl Game {
    /// Everybody whom a falling claw could hit.
    fn figures(&self, p: V, reach: f32) -> Vec<(usize, Block)> {
        (0..self.guards.len())
            .filter(|&i| !self.guards[i].dormant && self.carry != Some(i) && (self.guards[i].b.p - p).len() < reach + 3.)
            .map(|i| (i, self.figure(i)))
            .collect()
    }
    /// What the claw has under it when it comes to rest there.
    fn landed_on(&self, at: V, i: usize, w: &[Block]) -> (Catch, usize) {
        if let Some(k) = (0..self.loot.len()).find(|&k| (self.loot[k].p + Y * 0.12 - at).len() < 0.6) {
            return (Catch::Loot, k);
        }
        match i.checked_sub(self.w.len()) {
            Some(k) => (Catch::Crate, k),
            None if matches!(w[i].kind, Kind::City | Kind::Glass) || at.1 < DEEP => (Catch::Nothing, 0),
            None if self.grapple_near(at) => (Catch::Nothing, 0),
            None => (Catch::Solid, i),
        }
    }
    /// So close that there is nothing to pull.
    fn grapple_near(&self, at: V) -> bool {
        (at - self.b.p).flat().len() < CLOSE && (at.1 - self.b.p.1).abs() < 1.9
    }
    fn whom(&self, i: usize) -> Catch {
        match self.guards[i].up() {
            false => Catch::Body,
            true if grapple::heavy(&self.guards[i]) => Catch::Heavy,
            true => Catch::Person,
        }
    }

    // --- before the shot ----------------------------------------------------

    /// Where a claw would come to rest that is shot past everything, or why nothing comes
    /// of it. `off` is something smooth that it bounces off: how far away, and which way
    /// that looks.
    pub fn foresee(&self, e: V, d: V, far: f32, off: Option<V>, w: &[Block]) -> Result<Prospect, &'static str> {
        const DT: f32 = 1. / 120.;
        let hand = self.reel_in();
        let all = around(w, hand, LINE + 1.);
        let people = self.figures(hand, LINE);
        // It falls in the plane of the shot, more or less, and so does the line. That leaves
        // a small part of the town to look at. After a rebound it is another plane.
        let slab = |tip: V| {
            let to = (tip - hand).flat();
            let aside = if to.len() > 1. { to.unit() } else { d.flat().unit() };
            let aside = V(-aside.2, 0., aside.0);
            let list: Vec<(usize, Block)> = all.iter().filter(|(_, b)| (b.p - hand).dot(aside).abs() < b.h.dot(aside.abs()) + 1.6).copied().collect();
            (aside, list)
        };
        // The flight, by the same steps as `claw_flies`.
        let (mut tip, mut out) = (e + d * 0.25, 0.25);
        while !Stray::begins(out, far - out) && far - out > PACE * DT {
            (tip, out) = (tip + d * (PACE * DT), out + PACE * DT);
        }
        let hit = off.filter(|_| far <= LINE);
        if let Some(n) = hit {
            tip = e + d * far + n * 0.012;
        }
        let mut s = Stray::new(d, hit, out);
        let (mut middle, mut close) = (tip, Vec::new());
        let mut gone = Vec::new();
        let mut look = true;
        let (mut aside, mut thin) = slab(tip);
        for _ in 0..(PATIENCE / DT) as usize {
            if (tip - hand).dot(aside).abs() > 0.8 {
                (aside, thin) = slab(tip);
            }
            if look || (tip - middle).len() > 2. {
                middle = tip;
                let zone = Block { p: tip, h: V(2.8, 2.8, 2.8), kind: Kind::Body };
                close = all.iter().filter(|(i, b)| b.overlaps(zone) && !gone.contains(i)).copied().collect();
                look = false;
            }
            let (at, what, index, normal) = match s.fall(&mut tip, hand, &close, &people, DT) {
                Met::Pane(i, _) => {
                    gone.push(i);
                    look = true;
                    continue;
                }
                Met::Land(at, n, i) => {
                    let (what, index) = self.landed_on(at, i, w);
                    (at, what, index, n)
                }
                Met::Who(at, i) => (at, self.whom(i), i, s.v.unit() * -1.),
                _ => {
                    if s.still > STILL {
                        return Err("NOTHING BELOW");
                    }
                    if s.step.is_multiple_of(LAYS) {
                        s.lay(hand, tip, &thin);
                    }
                    continue;
                }
            };
            if what == Catch::Nothing {
                return Err(if self.grapple_near(at) { "TOO CLOSE" } else { "NOTHING TO HOLD ON TO" });
            }
            if !s.lay(hand, tip, &thin) {
                return Err("THE LINE WOULD SLIP");
            }
            let (_, over) = self.leg(&s, at, normal, index, w, what == Catch::Solid);
            return Ok(Prospect { what, index, at, normal, far: (at - e).len(), glass: !gone.is_empty(), over, hangs: false, falls: true, why: "" });
        }
        Err("NOTHING BELOW")
    }
    /// The next stretch of the pull: which way the wall at its end looks, and the edge there
    /// that the player climbs onto. With `ends` the last stretch counts, too.
    fn leg(&self, s: &Stray, tip: V, normal: V, index: usize, w: &[Block], ends: bool) -> (V, Option<Edge>) {
        match s.bends.first() {
            // Up to an edge, and onto what is behind it. Anything lower is only passed.
            Some(b) if b.top && b.at.1 > self.b.p.1 + 0.5 => (b.out, self.edge_above(b.block, b.at - b.out * OFF - Y * 0.08, b.out, w)),
            Some(b) => (b.out, None),
            None if ends => (normal, self.edge_above(index, tip, normal, w)),
            None => (normal, None),
        }
    }

    // --- every step ---------------------------------------------------------

    /// From now on the claw falls. `off` is the surface that has thrown it back.
    pub fn goes_astray(&mut self, off: Option<V>) {
        let goal = Some(self.prospect()).filter(|p| p.falls).map(|p| p.at);
        let g = &mut self.grapple;
        g.stray = Stray { goal, ..Stray::new(g.way, off, g.out) };
        g.what = Catch::Nothing;
        g.turn(Phase::Fall);
    }
    /// FIRE while it falls: back with it, for another try.
    pub fn call_back(&mut self) {
        if self.grapple.phase == Phase::Fall && self.grapple.t > 0.12 {
            self.wind_in(true);
        }
    }
    pub fn claw_falls(&mut self, dt: f32, drops: bool, w: &[Block]) {
        if drops {
            return self.wind_in(true);
        }
        let hand = self.reel_in();
        let lays = self.grapple.stray.step.is_multiple_of(LAYS);
        if lays && self.grapple.stray.step > 0 {
            let all = around(w, hand, LINE + 1.);
            let tip = self.grapple.tip;
            self.grapple.stray.lay(hand, tip, &all);
        }
        if self.grapple.stray.lies > 0. {
            return self.claw_lies(dt, hand, w);
        }
        let mut tip = self.grapple.tip;
        let (close, people) = (around(w, tip, 1.6), self.figures(tip, 2.));
        let g = &mut self.grapple;
        let met = g.stray.fall(&mut tip, hand, &close, &people, dt);
        g.tip = tip;
        g.way = g.stray.v.unit();
        g.out = g.stray.length(hand, tip);
        g.load = 0.;
        // The spool sings as fast as the claw falls, although most of that line only hangs.
        g.speed = g.stray.v.len() * if g.stray.spent { 0.8 } else { 1. };
        match met {
            Met::Air => {}
            Met::End => {
                g.taut = 0.;
                self.sounds.push(Cue::Brake);
            }
            Met::Pane(i, at) => self.shatter(i, shards::Blow::new(at, self.grapple.way * 9., 0.10)),
            Met::Knock(at, n, i, hard) => {
                if hard > 1.6 {
                    let made = stuff(w[i].kind);
                    self.sounds.push(Cue::Clatter(at, made, (hard / 16.).clamp(0.12, 1.)));
                    self.noise.push((at, 4. + (hard * 0.2).min(3.)));
                    if hard > 5. {
                        self.sparks_fly(at, n, made);
                    }
                }
            }
            Met::Who(at, i) => {
                let what = self.whom(i);
                return self.caught(at, what, i, w);
            }
            Met::Land(at, n, i) => return self.comes_down(at, n, i, w),
        }
        let g = &self.grapple;
        if g.stray.still > STILL || g.t > PATIENCE {
            self.say("NOTHING TO HOLD ON TO");
            self.wind_in(true);
        }
    }
    /// It clatters down, and for a moment lies there while the motor takes up the slack.
    fn comes_down(&mut self, at: V, n: V, i: usize, w: &[Block]) {
        let hard = self.grapple.stray.v.len();
        let made = stuff(w[i].kind);
        self.sounds.push(Cue::Clatter(at, made, (hard / 20.).clamp(0.25, 1.)));
        self.noise.push((at, if made == Stuff::Metal { 8. } else { 6. }));
        if hard > 6. {
            self.sparks_fly(at, n, made);
        }
        // Whoever stands right beside it and carries no weapon has had enough of the evening.
        let near = |b: &Guard| b.up() && !b.hostile() && !b.sleep && (b.b.p - at).len() < 2.6;
        for k in (0..self.guards.len()).filter(|&k| near(&self.guards[k])).collect::<Vec<_>>() {
            self.panic(k, at);
        }
        let g = &mut self.grapple;
        (g.stray.lies, g.stray.knock, g.normal, g.speed) = (dt_least(), 0., n, 0.);
    }
    fn claw_lies(&mut self, dt: f32, hand: V, w: &[Block]) {
        let (tip, n, on) = (self.grapple.tip, self.grapple.stray.normal, self.grapple.stray.on);
        let g = &mut self.grapple;
        let s = &mut g.stray;
        s.step += 1;
        s.knock += dt;
        s.lies += dt;
        let long = s.length(hand, tip);
        // The motor gathers speed. As the slack goes, the claw is dragged along the ground.
        let wind = (260. * s.lies).min(38.);
        s.paid = (s.paid - wind * dt).max(long);
        (g.speed, g.load, g.out) = (wind * 0.5, 0.15, long);
        let mut held = false;
        if n.1 > 0.5 && s.lies > 0.05 {
            let to = (s.used(hand).1 - tip).flat();
            let next = tip + to.unit() * (3.2 * dt);
            // An edge, or something that stands in the way: that is better still.
            let near = around(w, next, 0.3);
            let carried = near.iter().any(|(i, b)| *i == on && b.ray(next + Y * 0.05, Y * -1.) < 0.1);
            let blocked = near.iter().any(|(i, b)| *i != on && b.kind != Kind::Glass && within(b, next + Y * 0.02));
            held = !carried || blocked;
            if !held {
                g.tip = next;
            }
        }
        let first = s.lies > 0.05 && s.lies - dt <= 0.05;
        let tight = s.paid <= long + 0.02 && s.lies > 0.13;
        if first && n.1 > 0.5 && !held {
            self.sounds.push(Cue::Scrape(tip, stuff(w[on].kind)));
        }
        if !(tight || held || self.grapple.stray.lies > 0.4) {
            return;
        }
        let tip = self.grapple.tip;
        let (what, i) = self.landed_on(tip, on, w);
        if what == Catch::Nothing {
            if !self.grapple_near(tip) {
                self.say("NOTHING TO HOLD ON TO");
            }
            return self.wind_in(true);
        }
        self.caught(tip, what, i, w);
    }
    /// It has got hold of something, wherever it fell.
    fn caught(&mut self, at: V, what: Catch, i: usize, w: &[Block]) {
        let hand = self.reel_in();
        let all = around(w, hand, LINE + 1.);
        // Both hands are full, or the line has got caught in something on the way.
        if self.line_busy() || !self.grapple.stray.lay(hand, at, &all) {
            self.say("THE LINE SLIPS OFF");
            return self.wind_in(true);
        }
        let g = &mut self.grapple;
        g.normal = if matches!(what, Catch::Person | Catch::Body | Catch::Heavy) { g.way * -1. } else { g.stray.normal };
        self.bite(at, what, i, w);
        if self.grapple.phase == Phase::Pull {
            self.next_leg(w);
        }
    }
    /// The pull goes on to the next corner of the line, or to the claw.
    fn next_leg(&mut self, w: &[Block]) {
        let g = &self.grapple;
        let (normal, over) = self.leg(&g.stray, g.tip, g.stray.normal, g.index, w, g.what == Catch::Solid);
        let g = &mut self.grapple;
        (g.normal, g.over, g.above, g.best, g.stuck) = (normal, over, false, 999., 0.);
    }
    /// While the player is pulled or hangs: has the line come off a corner?
    pub fn unbend(&mut self, w: &[Block]) {
        if self.grapple.stray.bends.is_empty() {
            return;
        }
        // Never while climbing over the edge that it lies on: that is where the ride ends.
        if self.grapple.over.is_some() {
            return;
        }
        let hand = self.reel_in();
        let g = &self.grapple;
        let next = g.stray.bends.get(1).map_or(g.tip, |b| b.at);
        let all = around(w, hand.mix(next, 0.5), (next - hand).len() * 0.5 + 0.5);
        if between(hand, next, &all).is_none() || (self.pass_by() - self.b.p).len() < 0.3 {
            self.grapple.stray.bends.remove(0);
            self.next_leg(w);
        }
    }
    /// Where the feet go to get around the first corner: up beside it, then across.
    pub fn pass_by(&self) -> V {
        let Some(b) = self.grapple.stray.bends.first() else { return self.grapple.tip };
        let next = self.grapple.stray.bends.get(1).map_or(self.grapple.tip, |b| b.at);
        if !b.top {
            return b.at + b.out * 0.5 - Y * 1.1;
        }
        // On which side of the wall is the player?
        let inside = (self.b.p - b.at).dot(b.out) > 0.;
        if inside && self.b.p.1 < b.at.1 {
            return b.at + b.out * 0.42 + Y * 0.25;
        }
        b.at + (next - b.at).flat().unit() * 0.6 + Y * 0.22
    }
    /// Which way something on the line is dragged: to the hand, or to the corner before it.
    pub fn drag_to(&mut self, at: V, w: &[Block]) -> V {
        let hand = self.reel_in();
        if self.grapple.stray.bends.is_empty() {
            return hand;
        }
        let (last, before) = {
            let b = &self.grapple.stray.bends;
            (b[b.len() - 1].at, b.len().checked_sub(2).map_or(hand, |i| b[i].at))
        };
        let near = around(w, at.mix(before, 0.5), (at - before).len() * 0.5 + 0.5);
        if (at - last).len() < 0.7 || between(before, at, &near).is_none() {
            self.grapple.stray.bends.pop();
            self.grapple.best = 999.;
            return before;
        }
        last
    }
}
/// How the line hangs in a picture: over its corners, slack between them, and nowhere below
/// the ground that it falls on.
pub struct Drape {
    points: Vec<V>,
    /// Metres from one end to the other, without the slack.
    pub long: f32,
    /// How deep it hangs in the middle of a metre of it, roughly.
    slack: f32,
    under: Vec<Block>,
}
impl Drape {
    pub fn new(g: &Game, from: V, to: V) -> Self {
        let l = &g.grapple;
        let mut points = vec![from];
        points.extend(l.stray.bends.iter().map(|b| b.at));
        points.push(to);
        let long = points.windows(2).map(|p| (p[1] - p[0]).len()).sum::<f32>().max(0.02);
        // An arc that is `more` longer than its chord hangs so far below it.
        let more = if l.phase == Phase::Fall { (l.stray.paid - l.out).clamp(0., 12.) } else { 0. };
        let slack = (0.375 * more / long).sqrt();
        let under = if slack > 0. {
            let (mut low, mut high) = (from, from);
            for p in &points {
                low = V(low.0.min(p.0), low.1.min(p.1), low.2.min(p.2));
                high = V(high.0.max(p.0), high.1.max(p.1), high.2.max(p.2));
            }
            low.1 -= slack * long;
            let zone = Block { p: (low + high) * 0.5, h: (high - low) * 0.5 + V(0.5, 0.5, 0.5), kind: Kind::Body };
            g.w.iter().filter(|b| b.overlaps(zone)).copied().collect()
        } else {
            Vec::new()
        };
        Drape { points, long, slack, under }
    }
    /// The first corner, or the claw.
    pub fn first(&self) -> V {
        self.points[1]
    }
    /// The point at a share of the length, and how far it is into its stretch.
    fn stretch(&self, s: f32) -> (V, f32, f32) {
        let mut left = s * self.long;
        for p in self.points.windows(2) {
            let far = (p[1] - p[0]).len();
            if left <= far {
                let k = left / far.max(1e-4);
                return (p[0].mix(p[1], k), k, far);
            }
            left -= far;
        }
        (self.points[self.points.len() - 1], 1., 1.)
    }
    pub fn at(&self, s: f32) -> V {
        let (p, k, far) = self.stretch(s);
        p - Y * (self.slack * far * 4. * k * (1. - k))
    }
    /// What would hang inside of something lies on it. The straight way is free, so there
    /// is always room between the two.
    pub fn settle(&self, p: V, s: f32) -> V {
        if self.under.is_empty() {
            return p;
        }
        let high = self.stretch(s).0.1;
        let floor = self
            .under
            .iter()
            .filter(|b| (b.p.0 - p.0).abs() < b.h.0 && (b.p.2 - p.2).abs() < b.h.2 && b.top() > p.1 && b.top() < high + 0.02)
            .fold(p.1, |most, b| most.max(b.top() + 0.012));
        V(p.0, floor, p.2)
    }
}
/// A claw that lies there has done so for longer than no time at all.
fn dt_least() -> f32 {
    1e-4
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grapple::tests::{house, look, yard};
    const DT: f32 = 1. / 120.;

    /// Shoot, and wait until the claw has got hold of something or is home. How long it took,
    /// and the last place where it was.
    fn shoot(g: &mut Game) -> (f32, V) {
        g.attack(false);
        for i in 0..1200 {
            if !matches!(g.grapple.phase, Phase::Flight | Phase::Fall) {
                return (i as f32 * DT, g.grapple.tip);
            }
            g.spend(DT, &[]);
        }
        panic!("it never lands: {:?}", g.grapple);
    }

    #[test]
    fn a_shot_into_the_sky_falls_and_pulls_the_player_to_where_it_lands() {
        for up in [4., 12., 25.] {
            let mut g = yard(&[]);
            look(&mut g, V(0., 200. + up, -20.));
            let p = g.prospect();
            assert!(p.falls && p.good() && p.words() == "PULL ME THERE", "{p:?}");
            let (long, at) = shoot(&mut g);
            assert_eq!(g.grapple.phase, Phase::Pull, "{up}");
            assert!((0.5..3.).contains(&long) && (at.1 - 200.).abs() < 0.1, "{long} s, {at:?}");
            // The sign had told where. The motor drags the claw a little on the ground.
            assert!((p.at - at).len() < 1.2, "{:?} was promised, {at:?} it is", p.at);
            g.wait_home();
            g.spend(0.5, &[]);
            assert!((g.b.p - at).flat().len() < 3.5 && g.hp == 100. && g.b.ground, "{:?}", g.b.p);
            assert_eq!(g.ammo[HOOK], 2, "it did something, so it costs a round");
        }
    }

    #[test]
    fn the_drum_brakes_the_line_and_the_claw_swings_back_a_little() {
        let mut g = yard(&[]);
        look(&mut g, V(0., 212., -20.));
        g.attack(false);
        let (mut far, mut most, mut last) = (0f32, 0f32, 70.);
        let mut turned = false;
        while g.grapple.phase != Phase::Pull {
            g.spend(DT, &[]);
            let d = (g.grapple.tip - g.reel_in()).len();
            most = most.max(d);
            let speed = g.grapple.stray.v.len();
            if g.grapple.phase == Phase::Fall && !g.grapple.stray.spent {
                assert!(speed <= last + 0.3, "faster at the end of the line: {speed} after {last}");
                last = speed;
            }
            turned |= g.grapple.stray.spent && d < far;
            far = d;
        }
        assert!(turned && last < 16. && most > LINE - 1. && most < LINE + 0.3, "{most} m of line, {last} m/s at its end");
    }

    #[test]
    fn a_claw_that_falls_behind_an_edge_brings_the_player_onto_the_roof() {
        let mut g = yard(&[house(7.)]);
        // Over the roof, into the sky.
        look(&mut g, V(1., 211., -12.));
        let p = g.prospect();
        assert!(p.falls && p.words() == "PULL OVER THE EDGE", "{p:?}");
        shoot(&mut g);
        assert!(g.grapple.stray.bends.len() == 1 && (g.grapple.hold().1 - 207.).abs() < 0.1, "{:?}", g.grapple.stray);
        g.wait_home();
        g.spend(1., &[]);
        assert!(g.b.ground && (g.b.p.1 - 207.).abs() < 0.01 && g.hp == 100., "{:?}", g.b.p);
    }

    #[test]
    fn the_pull_goes_around_corners_and_never_through_a_wall() {
        // A wall without anything to stand on, and the ground behind it.
        let wall = Block::new(V(0., 201.6, -8.), V(12., 1.6, 0.15));
        let mut g = yard(&[wall]);
        look(&mut g, V(0., 206., -10.));
        shoot(&mut g);
        assert!(g.grapple.phase == Phase::Pull && !g.grapple.stray.bends.is_empty(), "{:?}", g.grapple);
        for _ in 0..400 {
            g.spend(DT, &[]);
            assert!(!wall.overlaps(bounds(g.b.p, LOW)), "in the wall at {:?}", g.b.p);
        }
        assert!(!g.grapple.out() && g.b.p.2 < -9. && g.hp == 100., "{:?}", g.b.p);
        // Down from a roof, over its edge, to the street.
        let mut g = yard(&[house(9.)]);
        g.b = body(V(0., 209., -16.));
        g.b.ground = true;
        look(&mut g, V(0., 214., 0.));
        shoot(&mut g);
        g.wait_home();
        g.spend(0.6, &[]);
        assert!(g.b.p.1 < 200.1 && g.b.p.2 > -11. && g.hp == 100., "{:?} {}", g.b.p, g.hp);
    }

    #[test]
    fn a_smooth_tower_throws_the_claw_back_and_it_falls_to_its_foot() {
        let mut g = yard(&[Block { kind: Kind::City, ..house(40.) }]);
        look(&mut g, V(0., 206., -12.));
        let p = g.prospect();
        assert!(p.falls && p.good(), "{p:?}");
        let (_, at) = shoot(&mut g);
        assert!((p.at - at).len() < 1.2 && at.2 > -12. && at.1 < 200.1, "{at:?}");
    }

    #[test]
    fn beside_the_platform_it_finds_nothing_and_comes_home_with_its_round() {
        let mut g = yard(&[]);
        g.b.p = V(0., 200., -29.);
        look(&mut g, V(0., 203., -60.));
        let p = g.prospect();
        assert!(!p.good() && p.words() == "NOTHING BELOW", "{p:?}");
        g.attack(false);
        assert_eq!(g.ammo[HOOK], 2);
        let long = g.wait_home();
        assert!(g.ammo[HOOK] == 3 && long < PATIENCE + 1.5, "{long} s");
        assert!((g.b.p - V(0., 200., -29.)).len() < 0.01);
    }

    #[test]
    fn crouch_and_a_second_shot_call_it_back_and_cost_nothing() {
        for key in [0, 1] {
            let mut g = yard(&[]);
            look(&mut g, V(0., 215., -20.));
            g.attack(false);
            g.wait_for(Phase::Fall);
            g.spend(0.4, &[]);
            if key == 0 { g.attack(false) } else { g.key(keys::SNEAK) }
            g.spend(DT * 2., &[]);
            assert_eq!(g.grapple.phase, Phase::Back);
            assert!(g.wait_home() < 1.2);
            assert_eq!(g.ammo[HOOK], 3);
        }
    }

    #[test]
    fn it_takes_railings_crates_cards_and_people() {
        // It lands at the same place each time: put things there.
        let mut g = yard(&[]);
        look(&mut g, V(0., 212., -20.));
        let at = g.prospect().at;
        let rail = Block { p: at + Y * 0.5, h: V(5., 0.5, 0.03), kind: Kind::Rail };
        let mut h = yard(&[rail]);
        (h.yaw, h.pitch) = (g.yaw, g.pitch);
        let (_, tip) = shoot(&mut h);
        assert!(h.grapple.phase == Phase::Pull && tip.1 > at.1 + 0.05, "{at:?} {:?}", h.grapple);
        let mut h = g.clone();
        h.boxes.push(body(at));
        shoot(&mut h);
        assert_eq!((h.grapple.phase, h.grapple.what), (Phase::Fetch, Catch::Crate));
        h.wait_home();
        assert!((h.boxes[0].p - h.b.p).flat().len() < 3., "{:?}", h.boxes[0].p);
        let mut h = g.clone();
        h.loot.push(Loot { p: at, item: Item::Card, id: 0 });
        shoot(&mut h);
        h.wait_home();
        assert!(h.card, "the card stays there");
        let mut h = g.clone();
        let i = h.guards.iter().position(|b| b.role == Role::Guard).unwrap();
        h.guards[i].sleep = false;
        h.guards[i].b.p = at;
        assert_eq!(h.prospect().words(), "PULL OFF THEIR FEET");
        shoot(&mut h);
        assert_eq!((h.grapple.phase, h.grapple.what), (Phase::Fetch, Catch::Person));
    }

    #[test]
    fn a_saved_game_goes_on_in_the_middle_of_the_fall() {
        for wait in [0.35, 0.8, 1.6, 2.2] {
            let mut g = yard(&[house(7.)]);
            look(&mut g, V(1., 211., -12.));
            g.attack(false);
            g.spend(wait, &[]);
            assert!(g.grapple.out());
            g.sounds.clear();
            let mut h: Game = store::decode(&store::encode(&g)).unwrap();
            for _ in 0..500 {
                g.tick(DT, &[0; 512]);
                h.tick(DT, &[0; 512]);
            }
            assert!(g.b.p == h.b.p && g.ammo == h.ammo && g.grapple.phase == h.grapple.phase, "{wait}: {:?} and {:?}", g.b.p, h.b.p);
        }
    }

    #[test]
    fn a_guard_beside_the_landing_place_hears_the_claw_come_down() {
        let mut g = Game::new();
        (g.menu, g.cheats.unseen) = (false, true);
        g.no_radio();
        (g.round, g.ammo[HOOK]) = (HOOK, 9);
        let mut found = None;
        for k in 0..240 {
            (g.yaw, g.pitch) = ((k / 12) as f32 * 0.314, 0.2 + (k % 12) as f32 * 0.09);
            let q = g.prospect();
            // Far enough from the player that UNSEEN does not mute it, and with a floor for a guard.
            if q.falls && q.good() && q.normal.1 > 0.5 && (q.at - g.b.p).len() > 9. {
                let p = q.at + X * 2.5 + Y * 0.02;
                if !g.w.iter().any(|b| b.overlaps(bounds(p, HUMAN))) && below(&g.w, p + Y * 0.1, 1.) < 0.3 {
                    found = Some(p);
                    break;
                }
            }
        }
        let p = found.expect("no miss with a place for a guard beside it");
        let who = g.guards.iter().position(|b| b.role == Role::Guard).unwrap();
        g.guards.iter_mut().enumerate().filter(|(i, _)| *i != who).for_each(|(_, b)| b.hp = 0);
        g.guards[who].b = body(p);
        let (_, tip) = shoot(&mut g);
        assert!((tip - p).len() < 5., "it came down at {tip:?}, he stands at {p:?}");
        crate::tests::run(&mut g, 0.6);
        assert_ne!(g.guards[who].mind, Mind::Routine, "he has not noticed anything");
    }

    /// The real town, from the streets and from the roofs: whatever is shot at the sky comes
    /// to an end, never pulls anybody through a wall, and does what the sign has said.
    #[test]
    fn every_miss_in_the_real_town_ends_well() {
        let mut start = Game::new();
        start.menu = false;
        start.guards.iter_mut().for_each(|b| (b.sleep, b.found, b.missed) = (true, true, true));
        start.cams.iter_mut().for_each(|c| c.off = 9999.);
        (start.round, start.ammo[HOOK]) = (HOOK, 9);
        let (mut tried, mut useful, mut wrong) = (0, 0, Vec::new());
        let (mut slow, mut all) = (0f32, 0f32);
        for x in (-40..60).step_by(20) {
            for z in (-60..30).step_by(15) {
                let high = below(&start.w, V(x as f32, 40., z as f32), 60.);
                for y in [0.02, 40.02 - high] {
                    let p = V(x as f32, y, z as f32);
                    if start.w.iter().any(|b| b.overlaps(bounds(p, HUMAN))) || below(&start.w, p + Y * 0.1, 1.) > 0.5 {
                        continue;
                    }
                    for k in 0..6 {
                        let mut g = start.clone();
                        g.b = body(p);
                        g.b.ground = true;
                        (g.yaw, g.pitch) = (k as f32 * 1.0472 + 0.2, [0.1, 0.45, 0.9][k % 3]);
                        let clock = std::time::Instant::now();
                        let q = g.prospect();
                        let clock = clock.elapsed().as_secs_f32() * 1000.;
                        slow = slow.max(clock);
                        if !q.falls && q.good() || q.why == "TOO CLOSE" {
                            continue;
                        }
                        tried += 1;
                        all += clock;
                        useful += q.good() as usize;
                        let name = format!("{p:?} towards {:.2} {:.2}, {} at {:?}", g.yaw, g.pitch, q.words(), q.at);
                        println!("{name}");
                        let (_, tip) = shoot(&mut g);
                        let held = g.grapple.phase != Phase::Back;
                        if held != q.good() || held && (tip - q.at).len() > 1.5 {
                            wrong.push(format!("{name}: {:?} at {tip:?}", g.grapple.phase));
                        }
                        let mut long = 0.;
                        while g.grapple.out() && g.grapple.phase != Phase::Hang {
                            g.spend(DT, &[]);
                            long += DT;
                            assert!(long < 8., "{name}: never ends, {:?}", g.grapple);
                        }
                        if g.w.iter().any(|b| b.kind != Kind::Glass && b.overlaps(bounds(g.b.p + Y * 0.05, V(0.2, 0.4, 0.2)))) || g.hp < 100. {
                            wrong.push(format!("{name}: ended in something at {:?} with {}", g.b.p, g.hp));
                        }
                    }
                }
            }
        }
        println!("{tried} misses, {useful} of them good for something, the sign needs {:.2} ms, {slow:.2} at most", all / tried as f32);
        assert!(tried > 60 && useful * 3 > tried && wrong.len() * 20 < tried, "{} of {tried} went wrong:\n{}", wrong.len(), wrong.join("\n"));
    }
}
