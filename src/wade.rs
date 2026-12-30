//! Somebody goes through glass while it breaks: a body that is thrown, a guard, the player.
//! The glass makes way for them, and what they touch flies along.
//!
//! For the rules a broken pane is gone at once, so nothing stops anybody. But the pieces are
//! still there for the eye, and nobody walks through a sheet of glass like a ghost. So every
//! body near a breaking pane counts as another blow to it: a rod with round ends that moves
//! in a straight line ([`Pass`]). It is saved with the pane, and shards.rs works out the way
//! of all pieces from the blow and from that. When somebody turns or stops, the old line ends
//! and a new one begins, and only what they touch from then on changes its way.
use super::*;
use glazing::Make;
use heave::Limp;
use ragdoll::{ANKLE, HEAD, HIP};
use shards::{Blow, Leg, Pane};

/// As many lines as one pane remembers. That is enough for three people who fall through it
/// one after the other.
const MANY: usize = 16;
/// How far somebody may be from where the last line says, in metres.
const ASTRAY: f32 = 0.10;
/// Toughened glass has come down after so many seconds. The other kinds leave something in
/// the frame for good.
const DOWN: f32 = 1.5;
/// How quickly the player and everybody on their feet falls (physics.rs), and how much more
/// the camera needs in front of the chest: nothing may burst inside the eye.
pub const DROP: f32 = 22.;
const PLAYER: f32 = 0.40;

data! {
    /// Somebody on a straight way through breaking glass.
    #[derive(Copy, Debug)]
    struct Pass {
        /// 0 is the player, all others have a number of their own.
        who: u32,
        /// From when to when, in seconds after the blow.
        from: f32,
        till: f32,
        /// The lower and the upper end of the rod at the beginning, how fast each of them
        /// moves, and how thick the rod is.
        ends: [V; 2],
        ways: [V; 2],
        wide: f32,
        /// How much faster it falls every second. 0 for somebody who stands on something.
        pull: f32,
    }
}
impl Pass {
    pub fn rod(&self, t: f32) -> [V; 2] {
        let s = t - self.from;
        [0, 1].map(|i| self.ends[i] + self.ways[i] * s - Y * (0.5 * self.pull * s * s))
    }
    /// How far a place is from the surface of the body, which way that is, and how fast the
    /// body moves where it is closest.
    fn gap(&self, p: V, t: f32) -> (f32, V, V) {
        let [a, b] = self.rod(t);
        let d = b - a;
        let k = ((p - a).dot(d) / d.dot(d).max(1e-6)).clamp(0., 1.);
        let off = p - (a + d * k);
        let far = off.len();
        let n = if far > 1e-4 { off * (1. / far) } else { Y };
        (far - self.wide, n, self.ways[0].mix(self.ways[1], k) - Y * (self.pull * (t - self.from)))
    }
    /// How far a place is from the surface of the body, and which way that is.
    pub fn off(&self, p: V, t: f32) -> (f32, V) {
        let (gap, n, _) = self.gap(p, t);
        (gap, n)
    }
    #[cfg(test)]
    pub fn inside(&self, p: V, t: f32) -> bool {
        self.gap(p, t).0 < 0.
    }
    /// Nothing on it is faster than this between two moments.
    fn fast(&self, a: f32, b: f32) -> f32 {
        let at = |w: V, t: f32| (w - Y * (self.pull * (t - self.from))).len();
        self.ways.iter().map(|w| at(*w, a).max(at(*w, b))).fold(0., f32::max)
    }
    /// The same line as it would go on if nothing got in the way. What becomes of a piece
    /// must not depend on where the line ended in the end: when that turns out, the piece is
    /// on its way already.
    pub fn planned(&self) -> Self {
        Self { till: self.from + ahead(&self.ways), ..*self }
    }
    /// How close it would come to a place that does not move.
    pub fn closest(&self, p: V) -> f32 {
        let long = ahead(&self.ways);
        let at = |k: usize| self.from + long * k as f32 / 24.;
        let best = (0..=24).map(|k| (self.gap(p, at(k)).0, k)).min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
        // Once more, finer, around the best of them.
        (0..=8).map(|k| self.gap(p, (at(best) + long * (k as f32 / 4. - 1.) / 24.).clamp(self.from, self.from + long)).0).fold(9e9, f32::min)
    }
}

/// So many seconds a line looks ahead: three metres, or not much more than a blink for
/// somebody who stands.
fn ahead(ways: &[V; 2]) -> f32 {
    (3. / ways[0].len().max(ways[1].len()).max(0.1)).min(0.7)
}

/// Somebody touches a piece of glass.
#[derive(Clone, Copy, Debug)]
pub struct Bump {
    pub t: f32,
    /// From the body to the piece, and how fast the body moves there.
    pub n: V,
    pub way: V,
    /// How far aside it has to go until the body is past it, and when that is over at the
    /// latest.
    pub aside: f32,
    pub till: f32,
    /// Which of the lines it was.
    pub pass: usize,
}
/// When the first body touches a piece on its way, before the moment `till`. `size` is how
/// far the piece reaches from its middle.
pub fn bump(passes: &[Pass], leg: &Leg, size: f32, till: f32) -> Option<Bump> {
    let mut best: Option<Bump> = None;
    for (k, pass) in passes.iter().enumerate() {
        let end = best.map_or(till, |b| b.t).min(pass.till);
        let mut t = leg.t.max(pass.from).max(0.);
        if t >= end {
            continue;
        }
        // Go ahead as far as nothing can possibly happen, and look again.
        let most = pass.fast(t, end) + leg.speed(t).len().max(leg.speed(end).len()) + 0.01;
        for round in 0..40 {
            let p = leg.place(t);
            let (gap, n, way) = pass.gap(p, t);
            let gap = gap - size;
            if gap < 0.004 {
                if (leg.speed(t) - way).dot(n) < -1e-3 {
                    let ahead = way.unit();
                    let side = n - ahead * n.dot(ahead);
                    let aside = (pass.wide + size) * (1. - side.len()).max(0.);
                    best = Some(Bump { t, n, way, aside, till: pass.till, pass: k });
                    break;
                }
                // Already on its way out.
                if round > 0 || gap < -0.05 {
                    break;
                }
            }
            t += gap.max(0.003) / most;
            if t >= end {
                break;
            }
        }
    }
    best
}

/// Somebody who might get into the way of glass, at this moment.
struct Wader {
    who: u32,
    ends: [V; 2],
    ways: [V; 2],
    wide: f32,
    pull: f32,
}
impl Wader {
    fn upright(who: u32, feet: V, tall: f32, wide: f32, way: V, pull: f32) -> Self {
        Self { who, ends: [feet + Y * 0.32, feet + Y * (tall - 0.22)], ways: [way; 2], wide, pull }
    }
    /// Where the trunk and the legs of somebody without any strength are.
    fn limp(l: &Limp) -> [Self; 2] {
        let j = &l.joints;
        let speed = |pair: usize| (j.v[pair] + j.v[pair + 1]) * 0.5;
        let who = 1000 + 2 * l.who as u32;
        let pull = if l.still { 0. } else { ragdoll::PULL };
        [
            Self { who, ends: [j.mid(HIP), j.p[HEAD]], ways: [speed(HIP), j.v[HEAD]], wide: 0.23, pull },
            Self { who: who + 1, ends: [j.mid(ANKLE), j.mid(HIP)], ways: [speed(ANKLE), speed(HIP)], wide: 0.17, pull },
        ]
    }
    /// Is there glass of this pane on the way ahead that is not down yet? Then until when.
    fn meets(&self, pane: &Pane, t: f32) -> Option<f32> {
        let long = ahead(&self.ways);
        let ahead = Pass { who: 0, from: t, till: t + long, ends: self.ends, ways: self.ways, wide: self.wide, pull: self.pull };
        let mut last = None;
        for k in 0..=14 {
            let at = t + long * k as f32 / 14.;
            let [a, b] = ahead.rod(at).map(|p| p - pane.p);
            let r = self.wide;
            // The sheet itself, or the pieces on their way down on the side they fly to.
            let across = |n: V, a: V, b: V| (a.dot(n).min(b.dot(n)) - r, a.dot(n).max(b.dot(n)) + r);
            let (near, far) = across(pane.n * pane.side, a, b);
            let (left, right) = across(pane.u, a, b);
            let (low, high) = across(pane.v, a, b);
            let beside = left > pane.w || right < -pane.w || low > pane.h;
            let over = pane.flat && high < -pane.h;
            let sheet = near < 0.25 && far > -0.25 && high > -pane.h && (at < DOWN || pane.make != Make::Toughened);
            let deep = if pane.flat { 9. } else { 2.6 };
            let cloud = at < DOWN && near < deep && far > -0.8;
            if !beside && !over && (sheet || cloud) {
                last = Some((at + long / 14.).min(t + long));
            }
        }
        last
    }
}

impl Game {
    /// Everybody who could get into the way of glass near a place.
    fn waders(&self, near: impl Fn(V) -> bool) -> Vec<Wader> {
        let mut out = Vec::new();
        // The world may be slowed down for everybody but the player.
        let rate = self.world_rate();
        if near(self.b.p) && !self.cheats.fly {
            let tall = 1.76 - 0.70 * self.low;
            let pull = if self.b.ground { 0. } else { DROP / (rate * rate) };
            out.push(Wader::upright(0, self.b.p, tall, PLAYER, self.b.v * (1. / rate), pull));
        }
        for (i, g) in self.guards.iter().enumerate() {
            if near(g.b.p) && g.up() && !g.machine() && self.limp(i).is_none() {
                out.push(Wader::upright(1 + i as u32, g.b.p, 1.76, 0.29, g.b.v, if g.b.ground { 0. } else { DROP }));
            }
        }
        for l in self.limps.iter().filter(|l| near(l.joints.core())) {
            out.extend(Wader::limp(l));
        }
        out
    }
    /// Find out who goes through broken panes right now. Once per step, after everybody has
    /// moved.
    pub fn wade(&mut self) {
        for i in 0..self.breaks.len() {
            let b = &self.breaks[i];
            let t = self.clock - b.when - b.blow.late;
            let fresh = t < DOWN;
            if !fresh && b.passes.len() >= MANY {
                continue;
            }
            // Most of them are nowhere near.
            let reach = if fresh { 6. } else { 1.6 };
            let (p, h) = (b.pane.p, b.pane.h);
            let near = |q: V| {
                let d = (q + Y * 0.9 - p).abs() - h;
                d.0 < reach && d.2 < reach && d.1 < reach + 1.
            };
            let waders = self.waders(near);
            if waders.is_empty() {
                continue;
            }
            let pane = Pane::new(b);
            let b = &mut self.breaks[i];
            for w in waders {
                // As expected?
                if let Some(old) = b.passes.iter_mut().rev().find(|o| o.who == w.who && o.till > t) {
                    let [a, c] = old.rod(t);
                    if (a - w.ends[0]).len().max((c - w.ends[1]).len()) < ASTRAY {
                        continue;
                    }
                    old.till = t;
                }
                if b.passes.len() >= MANY {
                    continue;
                }
                if let Some(till) = w.meets(&pane, t) {
                    b.passes.push(Pass { who: w.who, from: t, till, ends: w.ends, ways: w.ways, wide: w.wide, pull: w.pull });
                }
            }
        }
    }
}

/// A body flies against a pane: where it goes through, and how hard that is for the glass.
/// The body itself does the rest ([`Pass`]), so the blow is only as wide as a shoulder.
pub fn barge(pane: &Block, l: &Limp, speed: V) -> Blow {
    let s = glazing::sheet(pane);
    let core = l.joints.core();
    let pace = speed.dot(s.n);
    let t = if pace.abs() > 0.5 { ((s.p - core).dot(s.n) / pace).clamp(0., 0.25) } else { 0. };
    Blow { flesh: true, ..Blow::on(pane, core + speed * t, speed * 0.8, 0.22) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walker(way: V) -> Pass {
        Pass { who: 0, from: 0., till: 1., ends: [Y * 0.3, Y * 1.5], ways: [way; 2], wide: 0.3, pull: 0. }
    }
    #[test]
    fn a_body_touches_what_is_in_its_way_and_nothing_else() {
        let pass = walker(X * 4.);
        let still = |p: V| Leg::still(0., p, shards::Turn::NONE);
        // A metre ahead: the surface gets there after 0.7 m.
        let hit = bump(&[pass], &still(V(1., 1., 0.)), 0., 9.).expect("in the way");
        assert!((hit.t - 0.175).abs() < 0.004 && hit.n.0 > 0.9, "{hit:?}");
        assert!(bump(&[pass], &still(V(1., 1., 0.35)), 0., 9.).is_none(), "beside it");
        assert!(bump(&[pass], &still(V(1., 1., 0.35)), 0.08, 9.).is_some(), "but a larger piece is touched");
        assert!(bump(&[pass], &still(V(5., 1., 0.)), 0., 9.).is_none(), "it stops before that");
        assert!(bump(&[pass], &still(V(1., 1., 0.)), 0., 0.1).is_none(), "not yet");
        assert!((pass.closest(V(2., 1., 0.5)) - 0.2).abs() < 0.01);
    }
}
