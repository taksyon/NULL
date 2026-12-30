//! Fire that spreads, and what puts it out.
//!
//! Spilled fuel burns, and so does most of what people own: sofas, books, curtains,
//! rubbish. Whatever stands next to a flame gets hot, and after a few seconds it
//! burns as well. Rain, pools and sprinklers (sprinkle.rs) end that, or an
//! extinguisher, or a guard with the presence of mind to use one. What is left is a
//! black patch, for the rest of the night.
//!
//! What the player can do with it:
//! * light a bottle at any flame and throw it,
//! * break an extinguisher, whose white cloud nobody can see through,
//! * hide behind smoke, or cut off a corridor: nobody walks through a fire,
//! * give the guards something better to look at.
use super::*;
use crate::clutter::Piece;

data! {
    /// Something that burns right now.
    #[derive(Copy, Debug)]
    struct Fire {
        /// Middle of its underside, and half its size.
        p: V,
        h: V,
        /// Seconds it has burned, and still will.
        age: f32,
        left: f32,
        /// Number of the thing that burns, see [`fuels`]. [`SPILL`] for burning liquid.
        fuel: usize,
        /// How far it is to the ceiling, where the smoke goes.
        roof: f32,
    }
}
/// `Fire::fuel` of a burning puddle.
pub const SPILL: usize = 99999;

impl Fire {
    /// How strong it is, 0..1: it has to catch first, and dies down at the end.
    pub fn vigor(&self) -> f32 {
        let catch = if self.fuel == SPILL { 0.3 } else { 2.2 };
        (0.25 + self.age / catch).min(1.) * (self.left / 1.6).min(1.)
    }
    /// The middle of what burns.
    pub fn mid(&self) -> V {
        self.p + Y * self.h.1
    }
    /// Distance from a point to the closest part of it. Flames reach upwards.
    pub fn gap(&self, q: V) -> f32 {
        let d = q - self.p;
        let up = self.h.1 * 2. + 0.5;
        V((d.0.abs() - self.h.0).max(0.), (d.1 - up).max(-d.1).max(0.), (d.2.abs() - self.h.2).max(0.)).len()
    }
    /// The same for somebody who stands there.
    pub fn touches(&self, feet: V, near: f32) -> bool {
        self.gap(feet + Y * 0.1).min(self.gap(feet + Y * 0.9)) < near
    }
}

/// How a thing takes to fire.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Nature {
    /// Burns this many seconds.
    Burns(f32),
    /// A gas bottle. Heat it, or hit it, and it bursts.
    Gas,
    /// A can of fuel: a puddle of fire.
    Fuel,
}
/// Something from clutter.rs that fire can do something with.
pub struct Fuel {
    pub p: V,
    pub h: V,
    pub nature: Nature,
}

fn nature(item: Piece) -> Option<Nature> {
    use Piece::*;
    Some(match item {
        Propane => Nature::Gas,
        Jerrycan => Nature::Fuel,
        // Paper and thin cloth: gone in a moment.
        Papers | Binder | Notebook | Clipboard | Books | Curtain | Carton | Photo => Nature::Burns(7.),
        Portrait | Landscape | Picture | Island | Socrates | Fortune | Wheat | Moon | Quill | Strandgade | Rembrandt
        | Toledo | Vanitas | Pareja | Umbrella | Elephant | Whitehorse | Rails | Pier => Nature::Burns(8.),
        Bag | Suitcase | SuitcaseB | Blanket | Pillows | RugRed | RugLong | RugGrey | RugNight | RugGold | RugBlood | RugAsh
        | Gasmask | Boots => Nature::Burns(10.),
        FernA | FernB | Broadleaf | Anthurium | Potplant => Nature::Burns(6.),
        TreeA | TreeB => Nature::Burns(10.),
        Crate | Monobloc | Tub | Chair | Dining | Stool | Barstool | Chess | Horse | Shark | Duck => Nature::Burns(12.),
        // Furniture that takes its time.
        Sofa | Armchair | Ottoman | Lounge | Daybed | Grandbed | Bedframe => Nature::Burns(20.),
        Clubsofa | Greenclub | Wingchair | Boardchair | Tuftchair | Barseat | Tuftbed => Nature::Burns(20.),
        Table | Sidetable | Chest | Bureau | Commode | Bookshelf | Drawers | Tallclock | Folding | Picnic => Nature::Burns(18.),
        Lowtable | Nesttables | Nightstand | Sideboard | Drinkscabinet | Chinacabinet => Nature::Burns(18.),
        Tyre => Nature::Burns(24.),
        _ => return None,
    })
}

/// Everything that can burn, in a fixed order. `Game::singe` has one number for each.
pub fn fuels() -> &'static [Fuel] {
    static FUELS: std::sync::OnceLock<Vec<Fuel>> = std::sync::OnceLock::new();
    FUELS.get_or_init(|| {
        let l = level();
        let mut out = Vec::new();
        for t in &l.things {
            let Some(nature) = nature(t.item) else { continue };
            // Goods inside a shelf are too many and too small to count one by one.
            if t.fit == clutter::Fit::Stowed {
                continue;
            }
            let b = t.bounds();
            out.push(Fuel { p: b.p - Y * b.h.1, h: b.h, nature });
        }
        out
    })
}
/// Distance between two boxes given by the middle of the underside and half the size.
fn apart(p: V, h: V, q: V, k: V) -> f32 {
    let d = (p + Y * h.1) - (q + Y * k.1);
    let g = |d: f32, a: f32, b: f32| (d.abs() - a - b).max(0.);
    V(g(d.0, h.0, k.0), g(d.1, h.1, k.1), g(d.2, h.2, k.2)).len()
}

/// Everything on fire at the same time, at most. The rest has to wait its turn.
const MOST: usize = 14;
/// Flames jump this far, in metres.
const LEAP: f32 = 1.1;
/// The simulation looks at slow things only every so many ticks.
const PACE: u32 = 12;
/// How long the powder of an extinguisher hangs in the air, and how far.
pub const DUST: f32 = 12.;
pub const DUST_REACH: f32 = 2.5;
/// How long a lit bottle burns before it goes out in the hand.
pub const WICK: f32 = 25.;
/// How many scorch marks are remembered.
const SCARS: usize = 24;

/// Every extinguisher in the level, by its number among the things.
pub fn extinguishers() -> &'static [usize] {
    static ALL: std::sync::OnceLock<Vec<usize>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let things = level().things.iter().enumerate();
        things.filter(|(_, t)| t.item == Piece::Extinguisher).map(|(i, _)| i).collect()
    })
}

impl Game {
    // --- setting things on fire ---------------------------------------------

    /// Burning liquid on the ground around `p`.
    pub fn spill(&mut self, p: V, r: f32, seconds: f32) {
        if self.pool_at(p).is_some() || self.fires.len() >= MOST {
            return;
        }
        let roof = wall(&self.w, p + Y * 0.3, Y).min(9.);
        self.fires.push(Fire { p, h: V(r, 0.08, r), age: 0., left: seconds, fuel: SPILL, roof });
        self.scar(p, r * 1.35);
        self.sounds.push(Cue::Ignite(p));
        // Whatever it splashes onto burns at once.
        for (k, f) in fuels().iter().enumerate() {
            if apart(p, V(r * 0.8, 0.1, r * 0.8), f.p, f.h) < 0.05 {
                self.catch(k);
            }
        }
    }
    /// Set one thing on fire.
    pub fn catch(&mut self, k: usize) {
        let f = &fuels()[k];
        if self.singe[k] >= 1. {
            return;
        }
        match f.nature {
            Nature::Gas => return self.rupture(k),
            Nature::Fuel => {
                self.singe[k] = 2.;
                return self.spill(f.p, 0.9, 11.);
            }
            Nature::Burns(seconds) => {
                if self.fires.len() >= MOST {
                    return;
                }
                self.singe[k] = 1.;
                let roof = wall(&self.w, f.p + Y * (f.h.1 * 2. + 0.05), Y).min(9.);
                self.fires.push(Fire { p: f.p, h: f.h, age: 0., left: seconds, fuel: k, roof });
                self.sounds.push(Cue::Ignite(f.p + Y * f.h.1));
                self.noise.push((f.p, 5.));
            }
        }
    }
    /// A gas bottle bursts.
    fn rupture(&mut self, k: usize) {
        if self.singe[k] < 1. {
            self.singe[k] = 2.;
            let f = &fuels()[k];
            self.explode(f.p + Y * f.h.1, 3.2);
        }
    }
    /// An explosion at `p` lights what is close, and leaves its mark.
    pub fn scorch(&mut self, p: V, r: f32) {
        let down = below(&self.w, p + Y * 0.1, 2.);
        if down < 2. {
            self.scar(p + Y * (0.1 - down), r * 0.42);
        }
        for (k, f) in fuels().iter().enumerate() {
            if self.singe[k] < 1. && apart(p, V(0.2, 0.2, 0.2), f.p, f.h) < r * 0.42 && visible(&self.w, p + Y * 0.15, f.p + Y * (f.h.1 * 2. + 0.06)) {
                self.catch(k);
            }
        }
    }
    fn scar(&mut self, p: V, r: f32) {
        if self.scars.len() >= SCARS {
            self.scars.remove(0);
        }
        self.scars.push((p, r));
    }

    // --- every tick ---------------------------------------------------------

    /// Is water falling on this place, from the sky or from the ceiling?
    pub fn drenched(&self, p: V) -> bool {
        if self.showered(p) {
            return true;
        }
        let open = level().zones.iter().find(|z| z.holds(p + Y * 0.1)).map_or(1., |z| z.open);
        open > 0.5 && wall(&self.w, p + Y * 0.05, Y) > 14.
    }
    /// Is there enough powder in the air here to choke a flame?
    fn smothered(&self, p: V) -> bool {
        self.mist.iter().any(|(q, left)| *left > 4. && (*q - p).len() < DUST_REACH + 0.7)
    }
    /// Everything about fire that has to happen each tick.
    pub fn blaze(&mut self, dt: f32) {
        for m in &mut self.mist {
            m.1 -= dt;
        }
        self.mist.retain(|m| m.1 > 0.);
        for (p, v, age) in &mut self.powder {
            *p = *p + *v * dt;
            *v = *v * (1. - 3. * dt);
            *age += dt;
        }
        self.powder.retain(|q| q.2 < 1.);
        for b in &mut self.bits {
            b.lit = (b.lit - dt).max(0.);
        }
        if let Some(b) = &mut self.held {
            b.lit = (b.lit - dt).max(0.);
        }
        if self.held.is_some_and(|b| b.lit > 0.) && (self.pool_at(self.b.p + Y * 0.6).is_some() || self.showered(self.b.p)) {
            self.held.as_mut().unwrap().lit = 0.;
            self.sounds.push(Cue::Douse(self.eye()));
        }
        if self.fires.is_empty() {
            return;
        }
        let slow = self.beat.is_multiple_of(PACE);
        for i in 0..self.fires.len() {
            let f = self.fires[i];
            let mut speed = 1.;
            if self.pool_at(f.p).is_some() {
                speed = 99.;
            } else if self.showered(f.p) {
                speed += 5.;
            }
            // Powder smothers everything.
            if self.smothered(f.mid()) {
                speed += 9.;
            }
            // Rain in the open ends it more quickly.
            if slow && self.drenched(f.p) {
                speed += PACE as f32;
            }
            let f = &mut self.fires[i];
            f.age += dt;
            f.left -= dt * speed;
        }
        for i in 0..self.fires.len() {
            let f = self.fires[i];
            if f.fuel != SPILL {
                self.singe[f.fuel] = 1. + (f.age / (f.age + f.left.max(0.))).min(1.);
            }
            // It hurts, but only where there are flames already.
            if f.vigor() > 0.4 {
                if f.touches(self.b.p, 0.34) {
                    self.wounded(dt * 16., None);
                }
                for g in 0..self.guards.len() {
                    if self.guards[g].hp > 0 && f.touches(self.guards[g].b.p, 0.22) {
                        self.strike(g, 4, O, false);
                    }
                }
            }
            if self.beat.is_multiple_of(9) {
                let r = |k: u32| chance(self.beat + k + i as u32 * 17) * 2. - 1.;
                let from = f.p + V(r(0) * f.h.0, f.h.1 * 2. + 0.1, r(1) * f.h.2);
                self.fx.push((from, V(r(2) * 0.5, 2.2 + r(3), r(4) * 0.5), 0.6, if r(5) > 0. { 0xffb347 } else { 0xff5a26 }));
            }
        }
        if slow {
            self.spread_fire(dt * PACE as f32);
            self.bystanders();
        }
        let gone: Vec<Fire> = self.fires.iter().copied().filter(|f| f.left <= 0.).collect();
        for f in gone {
            if f.fuel != SPILL {
                // Whatever is left of it is black, even if somebody was quick.
                self.singe[f.fuel] = self.singe[f.fuel].max(1.35);
            }
            self.sounds.push(Cue::Douse(f.mid()));
        }
        self.fires.retain(|f| f.left > 0.);
    }

    /// Heat up whatever stands next to a flame.
    fn spread_fire(&mut self, dt: f32) {
        let fires = self.fires.clone();
        let mut lit = Vec::new();
        let mut barrels = Vec::new();
        for f in fires.iter().filter(|f| f.vigor() > 0.5) {
            for (k, n) in fuels().iter().enumerate() {
                if self.singe[k] >= 1. || self.smothered(n.p) {
                    continue;
                }
                let gap = apart(f.p, f.h + Y * 0.25, n.p, n.h);
                if gap >= LEAP {
                    continue;
                }
                // In touch it takes two seconds, at arm's length ten. Wet things are slow.
                let mut rate = 0.1 + 0.4 * (1. - gap / LEAP);
                if self.drenched(n.p) {
                    rate *= 0.15;
                }
                self.singe[k] += rate * f.vigor() * dt;
                if self.singe[k] >= 1. {
                    self.singe[k] = 0.99;
                    lit.push(k);
                }
            }
            // Heat sets off barrels as well.
            for (k, (kind, at)) in PROPS.iter().enumerate() {
                if self.props[k] && *kind == Prop::Barrel && f.gap(*at + Y * 0.3) < 0.45 {
                    barrels.push(k);
                }
            }
        }
        for k in lit {
            self.catch(k);
        }
        for k in barrels {
            self.ignite(k);
        }
    }

    // --- people -------------------------------------------------------------

    /// The closest fire this character can see, and how far away it is.
    fn fire_in_view(&self, i: usize, far: f32) -> Option<(usize, f32)> {
        let head = self.guards[i].head();
        let near = |f: &Fire| f.gap(self.guards[i].b.p + Y);
        (0..self.fires.len())
            .map(|k| (k, near(&self.fires[k])))
            .filter(|(k, d)| *d < far && self.fires[*k].vigor() > 0.3 && visible(&self.w, head, self.fires[*k].mid() + Y * (self.fires[*k].h.1 + 0.2)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }
    /// Would this one try to put a fire out?
    fn brave(g: &Guard) -> bool {
        g.hostile() && !g.machine() && !g.boss && !g.dormant && !matches!(g.role, Role::Hunter | Role::Protector | Role::Warden | Role::Turret)
    }
    /// Everybody who sees flames does something about it: run, or go and look.
    fn bystanders(&mut self) {
        for i in 0..self.guards.len() {
            // Not everybody at the same moment.
            if !(self.beat / PACE + i as u32).is_multiple_of(4) || !self.guards[i].up() || self.guards[i].machine() || self.guards[i].dormant {
                continue;
            }
            let brave = Self::brave(&self.guards[i]);
            let Some((k, _)) = self.fire_in_view(i, if brave { 15. } else { 5.5 }) else { continue };
            let at = self.fires[k].p;
            if !self.guards[i].hostile() || self.guards[i].boss {
                self.panic(i, at);
            } else if brave && matches!(self.guards[i].mind, Mind::Routine | Mind::Suspicious) && self.guards[i].stun <= 0. {
                self.think(i, Mind::Investigate);
                self.guards[i].known = at;
                self.guards[i].attention = 3.;
                self.guards[i].focus = at + Y;
                if self.chat.is_none() && self.on_air.is_none() {
                    self.address(i, "aside.blaze", None);
                }
            }
        }
    }
    /// Somebody who looks into a fire puts it out. Returns true while busy with that.
    pub fn quench(&mut self, i: usize, dt: f32) -> bool {
        if self.fires.is_empty() || !Self::brave(&self.guards[i]) || self.guards[i].alert > 0.5 {
            return false;
        }
        let Some((k, gap)) = self.fire_in_view(i, 3.) else { return false };
        let to = self.fires[k].mid() - self.guards[i].b.p;
        self.halt(i, dt);
        if gap < 1. {
            // Not that close.
            let back = to.flat().unit() * -1.6;
            self.guards[i].b.v = back + Y * self.guards[i].b.v.1;
        }
        self.turn(i, to, dt, 7.);
        self.guards[i].motion.set(Act::Repair);
        self.guards[i].since = 0.;
        self.guards[i].known = self.fires[k].p;
        self.fires[k].left -= dt * 3.5;
        if (self.beat + i as u32 * 9).is_multiple_of(66) {
            self.sounds.push(Cue::Puff(self.guards[i].b.p + Y * 1.2));
        }
        // White powder all over it.
        if (self.beat + i as u32).is_multiple_of(3) {
            let r = |j: u32| chance(self.beat * 5 + j + i as u32 * 31) * 2. - 1.;
            let hand = self.guards[i].b.p + Y * 1.15 + to.flat().unit() * 0.45;
            let v = (self.fires[k].mid() + Y * 0.3 - hand) * 1.9 + V(r(0), r(1), r(2)) * 0.9;
            self.powder.push((hand, v, 0.));
        }
        if self.fires[k].left <= 0. && self.fires.len() == 1 && self.chat.is_none() && self.on_air.is_none() {
            // The last one is out.
            self.think(i, Mind::Routine);
            self.guards[i].attention = 0.;
            self.address(i, "aside.smoke", None);
        }
        true
    }
    /// Where nobody should walk: every fire and its reach.
    pub fn flames(&self) -> Vec<(V, f32)> {
        self.fires.iter().map(|f| (f.p, f.h.0.max(f.h.2) + 0.75)).collect()
    }
    /// Keep somebody on their feet out of the flames. Returns the push to add.
    pub fn shy(&self, p: V) -> V {
        let mut push = O;
        for f in &self.fires {
            let gap = f.gap(p + Y * 0.4);
            if gap < 0.7 {
                push = push + (p - f.p + X * 0.01).flat().unit() * (3. * (0.75 - gap));
            }
        }
        push
    }

    // --- extinguishers ------------------------------------------------------

    /// Break number `n` of the [`extinguishers`], or pull its pin.
    pub fn powder_burst(&mut self, n: usize) {
        if std::mem::replace(&mut self.spent[n], true) {
            return;
        }
        let t = &level().things[extinguishers()[n]];
        let b = t.bounds();
        // It goes off into the room, away from the wall behind it.
        let p = b.p + V(t.turn.sin(), 0.2, t.turn.cos()) * 0.9;
        self.mist.push((p, DUST));
        self.sounds.push(Cue::Powder(b.p));
        self.noise.push((b.p, 12.));
        for i in 0..self.guards.len() {
            // Coughing, for whoever stands in the middle of it.
            let g = &self.guards[i];
            if g.up() && !g.machine() && !g.dormant && (g.b.p + Y - p).len() < 1.9 {
                if g.hostile() {
                    let g = &mut self.guards[i];
                    g.stun = g.stun.max(1.8);
                    g.motion.set(Act::Stagger);
                } else {
                    self.panic(i, p);
                }
            }
        }
    }
    /// A round, a blade or a blast along a line: what it does to extinguishers and gas.
    pub fn puncture(&mut self, e: V, d: V, reach: f32) {
        let hit = |b: Block| b.ray(e, d) < reach + 0.05;
        for (n, &i) in extinguishers().iter().enumerate() {
            if !self.spent[n] && hit(level().things[i].bounds()) {
                self.powder_burst(n);
            }
        }
        for (k, f) in fuels().iter().enumerate() {
            let b = Block { p: f.p + Y * f.h.1, h: f.h, kind: Kind::Prop };
            if self.singe[k] < 1. && f.nature == Nature::Gas && hit(b) {
                self.rupture(k);
            }
        }
    }

    // --- lit bottles --------------------------------------------------------

    /// Is there a flame within reach to light the bottle in the player's hand?
    pub fn flame_at_hand(&self) -> bool {
        let unlit = self.held.is_some_and(|b| b.kind == toss::Junk::Bottle && b.lit <= 0.);
        unlit && {
            let q = self.b.p + Y * 0.9;
            let drum = |(i, p): (usize, &V)| self.burning(i) && (*p + Y * hearth::RIM - q).len() < 1.7;
            hearth::HEARTHS.iter().enumerate().any(drum)
                || self.fires.iter().any(|f| f.vigor() > 0.4 && f.gap(q) < 1.3)
                || candles().iter().any(|p| (*p - q).len() < 1.5)
        }
    }
    pub fn light_up(&mut self) {
        if let Some(b) = &mut self.held {
            b.lit = WICK;
            let at = self.eye() + self.dir() * 0.4;
            self.sounds.push(Cue::Kindle(at));
            self.say("LIT   /   [BLADE] TO THROW");
        }
    }
}

/// Every candle in the level.
fn candles() -> &'static [V] {
    static ALL: std::sync::OnceLock<Vec<V>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let things = level().things.iter().filter(|t| matches!(t.item, Piece::Candles | Piece::ShrineLit));
        // Those of the vigil in the street are part of the scenery (fittings.rs).
        // At the core of the tower they stand on the floor, south of its foot.
        let flame = |t: &clutter::Thing| t.p + if t.item == Piece::Candles { Y * 0.35 } else { V(0.07, 0.3, 0.95) };
        things.map(flame).chain([crowd::VIGIL + Y * 0.15]).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;

    fn quiet() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.no_radio();
        g
    }
    fn burn(g: &mut Game, seconds: f32) {
        for _ in 0..(seconds / DT) as usize {
            g.beat += 1;
            g.blaze(DT);
            g.sprinkle(DT);
        }
    }
    /// A place in the lobby with nothing around it, out of sight of the player.
    fn floor() -> V {
        V(-6., FLOOR[0], -40.)
    }

    #[test]
    fn one_thing_lights_the_next_but_not_in_the_rain() {
        assert!(fuels().len() > 300 && fuels().len() < 2000, "{} things burn", fuels().len());
        // Two things that burn for a while, close together, under a roof without sprinklers.
        let wet = Game::new();
        let slow = |f: &Fuel| matches!(f.nature, Nature::Burns(s) if s > 11.);
        let dry = |f: &Fuel| level::homes::inside(f.p) && !wet.drenched(f.p);
        let all = || fuels().iter().enumerate().filter(|(_, f)| slow(f));
        let pair = all().find_map(|(i, a)| {
            let near = all().find(|(j, b)| *j != i && (0.05..0.5).contains(&apart(a.p, a.h, b.p, b.h)) && dry(b));
            near.filter(|_| dry(a)).map(|(j, _)| (i, j))
        });
        let (i, j) = pair.expect("two things next to each other in Lethe House");
        let mut g = quiet();
        for who in &mut g.guards {
            who.hp = 0;
        }
        g.catch(i);
        burn(&mut g, 11.);
        assert!(g.singe[j] >= 1., "it only got {} hot", g.singe[j]);
        // In the end everything is black, and nothing burns twice.
        burn(&mut g, 150.);
        assert!(g.fires.is_empty(), "{} still burning", g.fires.len());
        assert_eq!(g.singe[i], 2.);
        g.catch(i);
        assert!(g.fires.is_empty());
        // Out in the open the sky takes care of it.
        let open = all().find(|(_, f)| wet.drenched(f.p)).unwrap().0;
        g.catch(open);
        let Nature::Burns(seconds) = fuels()[open].nature else { unreachable!() };
        burn(&mut g, seconds * 0.7);
        assert!(!g.fires.iter().any(|f| f.fuel == open), "the rain does nothing");
    }

    #[test]
    fn gas_bottles_burst_when_they_are_hit() {
        let mut g = quiet();
        g.guards.clear();
        let k = fuels().iter().position(|f| f.nature == Nature::Gas && f.p.1 > 3.).unwrap();
        let f = &fuels()[k];
        let e = f.p + V(0.9, 1.4, 0.9);
        g.b.p = O;
        g.puncture(e, (f.p + Y * f.h.1 - e).unit(), 0.5);
        assert!(g.singe[k] < 1., "the shot did not reach it");
        g.puncture(e, (f.p + Y * f.h.1 - e).unit(), 9.);
        assert_eq!(g.singe[k], 2.);
        assert!(g.waves.iter().any(|w| w.kind == shock::Blow::Fire));
        assert!(!g.scars.is_empty(), "it leaves a mark");
    }

    #[test]
    fn powder_hides_people_and_smothers_flames() {
        for n in 0..extinguishers().len() {
            let mut g = quiet();
            g.guards.truncate(1);
            let t = &level().things[extinguishers()[n]];
            let out = V(t.turn.sin(), 0., t.turn.cos());
            let p = t.p + out * 0.9;
            g.powder_burst(n);
            assert_eq!(g.mist.len(), 1);
            let floor = below(&g.w, p + Y * 0.3, 3.);
            g.spill(p + Y * (0.3 - floor), 0.5, 30.);
            burn(&mut g, 1.5);
            assert!(g.fogged(p + V(out.2, 0.2, out.0) * 3., p - V(out.2, -0.2, out.0) * 3.), "one can see through number {n}");
            g.b.p = p + Y * (0.3 - floor);
            assert!(g.shrouded());
            burn(&mut g, 5.);
            // Something outside of the cloud may have caught before.
            assert!(!g.fires.iter().any(|f| f.fuel == SPILL), "number {n} at {p:?} does not put anything out: {:?}", g.fires);
            burn(&mut g, DUST);
            assert!(!g.shrouded() && g.mist.is_empty());
            g.powder_burst(n);
            assert!(g.mist.is_empty(), "an empty one went off again");
        }
    }

    #[test]
    fn a_guard_puts_it_out_and_an_office_worker_runs() {
        let mut g = quiet();
        g.b.p = V(0., 0., 20.);
        let i = g.guards.iter().position(|b| b.role == Role::Guard).unwrap();
        let c = g.guards.iter().position(|b| b.role == Role::Scientist).unwrap();
        for (k, who) in g.guards.iter_mut().enumerate() {
            if k != i && k != c {
                who.hp = 0;
                who.found = true;
            }
        }
        let p = floor();
        g.guards[i].b.p = p + V(9., 0., 1.);
        g.guards[i].face = X * -1.;
        g.guards[c].b.p = p + V(-3.4, 0., 1.);
        // Not hot enough for the sprinklers, or it would be over too soon.
        g.nozzles.iter_mut().for_each(|n| n.heat = -99.);
        g.spill(p, 0.7, 60.);
        let mut sprayed = false;
        for _ in 0..(26. / DT) as usize {
            g.nozzles.iter_mut().for_each(|n| n.heat = -99.);
            g.tick(DT, &[0; 512]);
            sprayed |= !g.powder.is_empty();
        }
        assert!(sprayed && g.fires.is_empty(), "still burning: {:?}", g.fires);
        assert!(g.guards[i].hp > 0 && g.guards[c].hp > 0, "somebody walked into it");
        assert!((g.guards[c].b.p - p).len() > 4.5, "{:?} did not run", g.guards[c].b.p);
        assert!(g.at_ease(i), "back to the round: {:?}", g.guards[i].mind);
    }

    #[test]
    fn nobody_walks_through_a_fire() {
        let mut g = quiet();
        g.b.p = V(0., 0., 20.);
        g.guards.truncate(4);
        let i = 3;
        g.guards[i].role = Role::Civilian;
        let p = floor();
        let (from, to) = (p + X * 5., p - X * 5.);
        let nav = &level().nav;
        g.spill(p, 0.9, 500.);
        let shun = g.flames();
        let round = nav.path_around(from, to, &shun).expect("the lobby is wide enough");
        let mut last = from;
        for q in round {
            for k in 0..=10 {
                let at = last + (q - last) * (k as f32 / 10.);
                assert!((at - p).flat().len() > 1.3, "{at:?} is in the fire");
            }
            last = q;
        }
        // Somebody on their way there arrives, alive.
        g.guards[i].b.p = from;
        for _ in 0..(12. / DT) as usize {
            g.beat += 1;
            g.ways = 1;
            let w = g.scene();
            if g.go(i, to, 2.2, DT) {
                break;
            }
            for t in [&mut g.guards[i].repath] {
                *t = (*t - DT).max(0.);
            }
            g.blaze(DT);
            crate::physics::stride(&mut g.guards[i].b, HUMAN, &w, DT);
        }
        assert!(g.guards[i].hp > 0);
        assert!((g.guards[i].b.p - to).flat().len() < 1.5, "stuck at {:?}", g.guards[i].b.p);
    }

    #[test]
    fn a_bottle_can_be_lit_and_burns_where_it_breaks() {
        let mut g = quiet();
        g.guards.truncate(1);
        g.b.p = hearth::HEARTHS[0] + V(-1.1, 0., 0.4);
        assert!(!g.flame_at_hand(), "nothing in the hand");
        let i = g.bits.iter().position(|b| b.kind == toss::Junk::Bottle).unwrap();
        g.grasp(i);
        assert!(g.flame_at_hand());
        assert_eq!(g.target_use(), Some(world::Use::Light));
        g.interact();
        assert!(g.held.unwrap().lit > 20.);
        g.b.p = floor() + X * 5.;
        g.yaw = -std::f32::consts::FRAC_PI_2;
        g.pitch = -0.3;
        let before = g.light_at(g.b.p + Y, &g.scene());
        assert!(before > 0.5, "a burning bottle gives light, {before}");
        g.cool = 0.;
        g.attack(true);
        for _ in 0..240 {
            g.tick(DT, &[0; 512]);
        }
        assert_eq!(g.fires.len(), 1, "it should burn on the floor");
        assert!(g.fires[0].p.1.abs() < 0.4, "{:?}", g.fires[0].p);
        // One that is never thrown goes out by itself, or in the water.
        let i = g.bits.iter().position(|b| b.kind == toss::Junk::Bottle).unwrap();
        g.grasp(i);
        g.light_up();
        g.b.p = O;
        g.fires.clear();
        burn(&mut g, WICK + 0.1);
        assert_eq!(g.held.unwrap().lit, 0.);
    }
}
