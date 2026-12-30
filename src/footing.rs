//! Feet on narrow things: girders under a ceiling, the top of a wall, a beam across a room.
//!
//! Two questions belong together here.
//!
//! **Where do the feet end when an edge is climbed?** On top, if there is room to step onto. But
//! some edges are less deep than a person is wide. With a floor close behind it such a thing is a
//! railing or a window sill, and one goes right over it. Without one it is a girder, and whoever
//! climbs a girder wants to be on it: feet in the middle, one before the other. Only what is too
//! thin even for that, a fence or a board, leads down to the ground on the other side.
//!
//! **How does one stay up there?** People arrive with W still held from the run before, and a
//! girder is crossed in a tenth of a second. So the feet hold at the edge for a moment. A key
//! that is pressed anew, or a jump, tells that the player really wants to go on.
use super::*;

/// Less deep than this (metres), a top is nothing to step onto from the side.
pub const THIN: f32 = 0.5;
/// This much still carries two feet, one before the other.
const NARROW: f32 = 0.14;
/// With a floor this close below its top, a thing is a railing or a parapet and not a girder.
pub const RAILING: f32 = 1.4;
/// Seconds for which the feet stay at an edge although a key pushes them on.
const HOLD: f32 = 0.7;
/// How far around the place of arrival an edge matters.
const AROUND: f32 = 1.3;

data! {
    /// Feet that have just come up somewhere.
    #[derive(Copy, Default, Debug)]
    struct Foothold {
        /// Seconds for which they still hold.
        t: f32,
        /// The movement keys that have been down all the time since then, one bit each.
        held: u8,
    }
}

/// Is a solid something to balance on, when one comes at it along `n`? It needs the depth for
/// a foot, and must not be a mere post.
pub fn carries(b: &Block, n: V) -> bool {
    let across = V(n.2, 0., n.0).abs();
    2. * b.h.dot(n.abs()) >= NARROW && 2. * b.h.dot(across) >= THIN && b.kind != Kind::Rail
}

/// The girders, trays and ducts below the ceilings. They are ways of their own.
pub fn overhead(b: &Block) -> bool {
    matches!(b.kind, Kind::Beam | Kind::Tray | Kind::Duct)
}

/// The highest floor straight below a point, no higher than the point itself.
pub fn floor_below(w: &[Block], p: V) -> Option<f32> {
    w.iter()
        .filter(|s| (s.p.0 - p.0).abs() < s.h.0 && (s.p.2 - p.2).abs() < s.h.2)
        .map(|s| s.top())
        .filter(|y| *y < p.1 + 0.02)
        .max_by(f32::total_cmp)
}

/// Pulling oneself up by hand: the place on top of a girder in front of a body at `p` that
/// wants to go along `forward`. `None` if the solid is no girder, or if it has a floor right
/// behind it, which makes it a railing.
pub fn astride(p: V, forward: V, b: &Block, w: &[Block]) -> Option<V> {
    // The side of the solid that the body touches.
    let axis = [X, Z].into_iter().find(|a| ((p - b.p).dot(*a).abs() - (b.h + HUMAN).dot(*a)).abs() < 0.09)?;
    let ahead = axis * (b.p - p).dot(axis).signum();
    let depth = 2. * b.h.dot(axis);
    if depth >= 0.6 || forward.dot(ahead) < 0.5 || !carries(b, axis) {
        return None;
    }
    let along = V(axis.2, 0., axis.0);
    let middle = V(0., b.top(), 0.) + axis * b.p.dot(axis);
    let far = (b.h.dot(along) - 0.12).max(0.);
    let side = b.p.dot(along) + (p - b.p).dot(along).clamp(-far, far);
    let goal = middle + along * side;
    let behind = goal + ahead * (depth * 0.5 + HUMAN.0 + 0.03);
    (overhead(b) || floor_below(w, behind).is_none_or(|y| y < b.top() - RAILING)).then_some(goal)
}

/// The keys for walking that are down, one bit each: W, S, A, D.
fn walking(keys: &[u8]) -> u8 {
    [26, 22, 4, 7].iter().enumerate().map(|(i, k)| ((keys[*k] != 0) as u8) << i).sum()
}

impl Game {
    /// The feet have come up somewhere by Glitch or by hand. Close to an edge they hold on.
    pub fn arrive(&mut self) {
        let p = self.b.p + Y * 0.1;
        let edge = (0..8).any(|i| {
            let a = i as f32 * std::f32::consts::FRAC_PI_4;
            let beside = p + V(a.sin(), 0., a.cos()) * AROUND;
            floor_below(&self.w, beside).is_none_or(|y| y < self.b.p.1 - 1.2)
        });
        self.foothold = Foothold { t: if edge { HOLD } else { 0. }, held: 15 };
    }

    /// After a step on foot that began at `from`: back from the edge, if the feet still hold.
    pub fn hold_feet(&mut self, from: Body, keys: &[u8], w: &[Block], dt: f32) {
        let now = walking(keys);
        let f = &mut self.foothold;
        if f.t <= 0. {
            return;
        }
        f.t -= dt;
        // A new press or a jump ends it. So does letting go, because the next press is a new one.
        if now & !f.held != 0 || keys[44] != 0 && f.t < HOLD - 0.1 || self.b.v.1 > 0.5 {
            f.t = 0.;
            return;
        }
        // The last centimetre onto the edge, or a step on the way.
        if !from.ground {
            return;
        }
        f.held &= now;
        let stands = |p: V| floor_below(w, p + Y * CLIMB).is_some_and(|y| y > from.p.1 - CLIMB - 0.02);
        if stands(self.b.p) {
            return;
        }
        // Along the edge is still allowed.
        for (axis, other) in [(X, Z), (Z, X)] {
            let along = from.p + axis * (self.b.p - from.p).dot(axis);
            if stands(along) {
                (self.b.p, self.b.v, self.b.ground) = (V(along.0, from.p.1, along.2), self.b.v - other * self.b.v.dot(other), true);
                self.b.v.1 = 0.;
                return;
            }
        }
        self.b = Body { v: O, ..from };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{atomic::{AtomicUsize, Ordering}, Mutex};

    /// The mission without people and cameras.
    fn empty() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.cams.clear();
        g
    }

    /// Look from a place in all directions and climb whatever the marker promises. Then: did the
    /// feet end up on it, or on a floor right behind it?
    fn promises(g: &mut Game, p: V, pace: usize, mut tell: impl FnMut(&Game, glitch::Reach, String)) {
        for i in 0..24 * 9 {
            if i % pace != 0 {
                continue;
            }
            g.b = body(p);
            g.b.ground = true;
            (g.crouch, g.sneak, g.low) = (false, false, 0.);
            g.yaw = (i / 9) as f32 * std::f32::consts::TAU / 24.;
            g.pitch = 0.05 + (i % 9) as f32 * 0.13;
            let Some(r) = g.reach() else { continue };
            let Some((lip, n)) = r.ledge else { continue };
            let dot = bounds(lip - Y * 0.04 - n * 0.015, V(0.005, 0.005, 0.005));
            let what = g.w.iter().filter(|b| b.overlaps(dot))
                .map(|b| format!("{:?} {:.2} deep", b.kind, 2. * b.h.dot(n.abs()))).next().unwrap_or("?".into());
            tell(g, r, what);
        }
    }

    /// Everything the marker promises to climb, from everywhere: what became of it a second later?
    #[test]
    #[ignore = "a search over the whole mission, prints what goes wrong"]
    fn search_every_edge() {
        let g = empty();
        let mut spots = vec![];
        for (ix, iz) in (-48..=48).flat_map(|x| (-71..=26).map(move |z| (x, z))) {
            let (x, z) = (ix as f32 + 0.13, iz as f32 + 0.17);
            let mut tops: Vec<f32> = g.w.iter().filter(|b| (b.p.0 - x).abs() < b.h.0 && (b.p.2 - z).abs() < b.h.2).map(|b| b.top()).collect();
            tops.sort_by(f32::total_cmp);
            tops.dedup();
            for y in tops {
                let p = V(x, y + 0.01, z);
                if !g.w.iter().any(|b| b.overlaps(bounds(p, HUMAN))) {
                    spots.push(p);
                }
            }
        }
        println!("{} places", spots.len());
        let next = AtomicUsize::new(0);
        let all = Mutex::new(std::collections::BTreeMap::<String, (usize, usize, usize, usize, usize, f32, String)>::new());
        let seen = Mutex::new(std::collections::HashSet::new());
        std::thread::scope(|s| {
            for _ in 0..10 {
                s.spawn(|| {
                    let mut g = empty();
                    loop {
                        let Some(&p) = spots.get(next.fetch_add(1, Ordering::Relaxed)) else { return };
                        let mut cases = vec![];
                        promises(&mut g, p, 1, |g, r, what| cases.push((g.yaw, g.pitch, r, what)));
                        for (yaw, pitch, r, what) in cases {
                            let (lip, n) = r.ledge.unwrap();
                            let cell = |v: f32| (v * 1.5).round() as i32;
                            let key = (cell(lip.0), cell(lip.1), cell(lip.2), n.0 as i32, n.2 as i32);
                            let fresh = seen.lock().unwrap().insert(key);
                            let mut ends = vec![];
                            for keys in [&[][..], &[26], &[26, 225]] {
                                if !keys.is_empty() && !fresh {
                                    continue;
                                }
                                let mut down = [0u8; 512];
                                keys.iter().for_each(|k| down[*k] = 1);
                                g.b = body(p);
                                g.b.ground = true;
                                (g.crouch, g.sneak, g.low, g.hp) = (false, false, 0., 100.);
                                (g.yaw, g.pitch) = (yaw, pitch);
                                (g.mantle, g.slide, g.cool) = (None, 0., 0.);
                                if keys.is_empty() {
                                    // The quick way, for all of them.
                                    let mut b = g.arrival(r);
                                    let size = if r.low { LOW } else { HUMAN };
                                    let local = near(&g.scene(), r.p, size, 6.);
                                    for _ in 0..90 {
                                        b.v = b.v - b.v.flat() * 0.2;
                                        stride(&mut b, size, &local, 1. / 120.);
                                    }
                                    ends.push(b.p);
                                } else {
                                    g.b.v = g.dir().flat().unit() * if keys.len() > 1 { 8. } else { 5. };
                                    g.glitch();
                                    // The head sways a little, and the aim may just miss the edge.
                                    if (g.b.p - r.p).len() > 0.1 {
                                        ends.push(r.p);
                                        continue;
                                    }
                                    for _ in 0..76 {
                                        g.tick(1. / 120., &down);
                                    }
                                    ends.push(g.b.p);
                                }
                            }
                            let mut all = all.lock().unwrap();
                            let e = all.entry(what).or_default();
                            e.0 += 1;
                            if r.p.1 < lip.1 - RAILING {
                                e.4 += 1;
                                e.5 = e.5.max(lip.1 - r.p.1);
                            }
                            for (k, end) in ends.iter().enumerate() {
                                if floor_below(&g.w, *end).is_none_or(|y| y < r.p.1 - 1.25) {
                                    match k { 0 => e.1 += 1, 1 => e.2 += 1, _ => e.3 += 1 }
                                    if e.6.is_empty() {
                                        e.6 = format!("from {p:?} yaw {:.0} pitch {pitch:.2}: lip {lip:?} lands {:?} ends {end:?} case {k}", yaw.to_degrees(), r.p);
                                    }
                                }
                            }
                        }
                    }
                });
            }
        });
        for (what, (n, still, walk, run, over, deep, text)) in all.lock().unwrap().iter() {
            println!("{what:24} {n:6} climbs, falls: {still} at rest, {walk} walking, {run} running. Down behind it: {over}, up to {deep:.1} m. {text}");
        }
    }

    /// Aim at a point.
    fn aim(g: &mut Game, p: V) {
        let d = (p - g.eye()).unit();
        g.yaw = d.0.atan2(-d.2);
        g.pitch = d.1.asin();
    }

    /// The bug that this file was written for: the marker on a girder led right over it, and the
    /// player fell down on the other side. Now with the run-up still in the legs.
    #[test]
    fn a_girder_carries_whoever_climbs_it() {
        let mut g = empty();
        let beams: Vec<Block> = g.w.iter().filter(|b| b.kind == Kind::Beam).copied().collect();
        let mut keys = [0u8; 512];
        (keys[26], keys[225]) = (1, 1);
        let mut climbed = 0;
        for b in &beams {
            let (n, along, long) = if b.h.0 < b.h.2 { (X, Z, b.h.2) } else { (Z, X, b.h.0) };
            for (side, far, part) in [(1., 2.2, 0.1), (-1., 2.2, -0.3), (1., 4., 0.55), (-1., 4.5, -0.7)] {
                let lip = V(b.p.0, b.top(), b.p.2) + n * (side * b.h.dot(n)) + along * (long * part);
                let feet = lip + n * (side * far) - Y * 2.;
                let Some(y) = floor_below(&g.w, feet).filter(|y| *y > feet.1 - 2.5) else { continue };
                g.b = body(V(feet.0, y + 0.01, feet.2));
                (g.b.ground, g.crouch, g.sneak, g.low, g.slide) = (true, false, false, 0., 0.);
                if g.w.iter().any(|b| b.overlaps(bounds(g.b.p, HUMAN))) {
                    continue;
                }
                aim(&mut g, lip - Y * 0.05);
                let Some(r) = g.reach().filter(|r| r.ledge.is_some_and(|(l, _)| (l - lip).len() < 0.3)) else { continue };
                assert!((r.p.1 - b.top()).abs() < 0.01, "the way leads past {b:?} to {r:?}");
                g.b.v = g.dir().flat().unit() * 8.;
                g.glitch();
                for _ in 0..80 {
                    g.tick(1. / 120., &keys);
                }
                assert!((g.b.p.1 - b.top()).abs() < 0.4, "fell off {b:?}, now at {:?}", g.b.p);
                climbed += 1;
            }
        }
        assert!(climbed > 45, "only {climbed} climbs on {} girders", beams.len());
    }

    /// The feet hold at an edge only against a key that has been down since before. Whoever
    /// presses it anew wants to go, and so does whoever keeps pushing.
    #[test]
    fn a_new_step_leaves_the_edge_and_an_old_one_does_not() {
        let after = |keys: &[(usize, f32)]| {
            let mut g = empty();
            g.w = vec![Block::new(V(0., -0.5, 0.), V(20., 0.5, 20.)), Block { kind: Kind::Beam, ..Block::new(V(0., 2.85, -3.), V(6., 0.17, 0.2)) }];
            (g.boxes, g.doors, g.lifts, g.slings) = (vec![], vec![], vec![], vec![]);
            g.b = body(O);
            g.b.ground = true;
            aim(&mut g, V(0., 3., -2.8));
            g.glitch();
            assert!((g.b.p - V(0., 3.02, -3.)).len() < 0.01, "{:?}", g.b.p);
            for (key, time) in keys {
                let mut down = [0u8; 512];
                down[*key] = 1;
                (0..(time * 120.) as i32).for_each(|_| g.tick(1. / 120., &down));
            }
            g.b.p
        };
        // Held from before, and with nothing at all.
        assert!(after(&[(26, 0.6)]).1 > 3. && after(&[(0, 2.)]).1 > 3.);
        // Let go, and pressed again.
        assert!(after(&[(26, 0.1), (0, 0.1), (26, 0.8)]).1 < 0.1);
        // Another key than before.
        assert!(after(&[(26, 0.1), (22, 0.9)]).1 < 0.1);
        // Pushing on and on.
        assert!(after(&[(26, 1.8)]).1 < 0.1);
        // Along the girder nothing stops anybody.
        let p = after(&[(7, 0.6)]);
        assert!(p.1 > 3. && p.0 > 0.8, "{p:?}");
    }

    /// Jump and pull-up, without Glitch.
    #[test]
    fn a_girder_can_be_climbed_by_hand() {
        for yaw in [0f32, 0.5] {
            let mut g = empty();
            g.w = vec![Block::new(V(0., -0.5, 0.), V(20., 0.5, 20.)), Block { kind: Kind::Beam, ..Block::new(V(0., 2.4, -3.), V(6., 0.17, 0.2)) }];
            (g.boxes, g.doors, g.lifts, g.slings) = (vec![], vec![], vec![], vec![]);
            g.b = body(V(-1., 0.01, -1.));
            g.b.ground = true;
            g.yaw = yaw;
            let mut keys = [0u8; 512];
            (keys[26], keys[44]) = (1, 1);
            for _ in 0..200 {
                g.tick(1. / 120., &keys);
                if g.b.p.1 > 2.5 && g.mantle.is_none() {
                    keys = [0; 512];
                }
            }
            assert!((g.b.p.1 - 2.57).abs() < 0.02 && (g.b.p.2 + 3.).abs() < 0.3, "yaw {yaw}: {:?}", g.b.p);
        }
    }
}
