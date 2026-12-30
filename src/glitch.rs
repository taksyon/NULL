//! Glitch: finding out where a teleport ends up, and doing it.
//!
//! The rules, in the order they are tried:
//!
//! 1. **Ledge.** The aim touches a wall close below its upper edge, the edge
//!    of a slab overhead, or passes just above an edge. The player lands on
//!    top. The game shows this case with moving chevrons.
//! 2. **Point of aim.** Whatever the crosshair touches within range: stand on
//!    that floor, in front of that wall, under that ceiling.
//! 3. **Open air.** Nothing within range, so go the full distance.
//!
//! Rule 3 needs no floor. The moment the crosshair leaves the ground, the
//! target jumps out to maximum range instead of sticking to the last edge.
//!
//! Places are found by [`Field::place`], which takes one point, drops the feet
//! onto a floor if one is near and pushes the body out of walls. Both the
//! preview and the jump use the same answer, so they can't disagree.
use super::*;

/// Where a Glitch would end.
#[derive(Clone, Copy, Debug)]
pub struct Reach {
    /// Position of the feet.
    pub p: V,
    /// There is something to stand on.
    pub ground: bool,
    /// Only a crouched body fits.
    pub low: bool,
    /// Set when this is a climb: the point on the edge below the crosshair and
    /// the direction the wall faces. The renderer puts its chevrons there.
    pub ledge: Option<(V, V)>,
}

/// Height of the eyes above the feet, standing.
const EYES: f32 = 1.62;
/// A floor this far below the point of aim still catches the feet. More would
/// pull a shot at a high wall down to the street.
const CATCH: f32 = 2.15;
/// The highest sill, above the floor behind it, that one goes over instead of standing on it.
const WINDOW: f32 = 2.4;
/// Gap left between the body and a wall.
const GAP: f32 = 0.025;
/// A Glitch shorter than this isn't worth any Flux.
const SHORTEST: f32 = 0.45;

/// The part of the world a Glitch can touch. Collecting it once turns thousands
/// of boxes per question into a few dozen.
struct Field {
    solids: Vec<Block>,
    /// People in the way. Nobody can stand on them, unlike on solids.
    people: Vec<Block>,
}

impl Field {
    /// Everything around the line from `eye` to `eye + d * range`.
    fn new(g: &Game, eye: V, d: V, range: f32) -> Self {
        let half = d * (range * 0.5);
        let zone = Block {
            p: eye + half,
            // Room beside the line for the body, above it for a climb and
            // below it for the floor.
            h: half.abs() + V(1.6, 4.8, 1.6),
            kind: Kind::Body,
        };
        let crates = g.boxes.iter().map(|b| bounds(b.p, BOX));
        Self {
            solids: g.w.iter().copied().chain(crates).filter(|b| b.overlaps(zone)).collect(),
            people: g
                .guards
                .iter()
                .filter(|p| p.up())
                .map(|p| bounds(p.b.p, p.size()))
                .filter(|b| b.overlaps(zone))
                .collect(),
        }
    }

    /// First solid along a ray: distance and box.
    fn hit(&self, from: V, d: V) -> Option<(f32, Block)> {
        self.solids
            .iter()
            .map(|b| (b.ray(from, d), *b))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .filter(|h| h.0 < 900.)
    }

    /// Highest floor under a body at `q` whose top is between `q - CATCH` and
    /// `q + up`.
    fn floor(&self, q: V, up: f32) -> Option<f32> {
        self.solids
            .iter()
            .filter(|s| {
                (s.p.0 - q.0).abs() < s.h.0 + HUMAN.0 - 0.001
                    && (s.p.2 - q.2).abs() < s.h.2 + HUMAN.2 - 0.001
            })
            .map(|s| s.top())
            .filter(|top| (q.1 - CATCH..=q.1 + up).contains(top))
            .max_by(f32::total_cmp)
    }

    /// Fit a body of half size `size` around the point `q`. Returns the
    /// position of the feet and whether they stand on something.
    ///
    /// `up` is how far above `q` a floor may be. It lets a shot at the foot of
    /// a stair end on the first tread.
    fn place(&self, mut q: V, size: V, up: f32) -> Option<(V, bool)> {
        // Each round leaves one obstacle. Corners need two, niches three.
        for _ in 0..5 {
            let floor = self.floor(q, up);
            let p = V(q.0, floor.unwrap_or(q.1 - EYES), q.2);
            let me = bounds(p, size);
            let Some(b) = self.solids.iter().chain(&self.people).find(|b| b.overlaps(me)) else {
                return Some((p, floor.is_some()));
            };
            // Under a ceiling in midair: go lower.
            let under = b.p.1 - b.h.1;
            if floor.is_none() && under > p.1 + size.1 {
                q.1 -= me.top() - under + GAP;
                continue;
            }
            // Otherwise leave sideways, by the shortest way.
            let d = p - b.p;
            let out = b.h + size - d.abs();
            q = if out.0 < out.2 {
                q + X * (d.0.signum() * (out.0 + GAP))
            } else {
                q + Z * (d.2.signum() * (out.2 + GAP))
            };
        }
        None
    }

    /// Where the feet could go when the edge above `q` at the height `top` is climbed, the best
    /// place first, standing before crouched. `own` is the height the player comes from.
    fn steps(&self, q: V, n: V, block: &Block, behind: V, top: f32, own: f32) -> Vec<(V, V)> {
        let both = |x: V, y: f32| [(V(x.0, y, x.2), HUMAN), (V(x.0, y, x.2), LOW)];
        let depth = 2. * block.h.dot(n.abs());
        if depth >= footing::THIN {
            // Far enough in to stand behind the edge.
            return both(q - n * (HUMAN.0 + 0.03), top).to_vec();
        }
        let floor = footing::floor_below(&self.solids, V(behind.0, top, behind.2));
        let close = |far: f32| floor.is_some_and(|y| y > top - far);
        let over = |near: bool| {
            let y = if near { self.floor(V(behind.0, top, behind.2), 0.02) } else { floor };
            both(behind, y.unwrap_or(top))
        };
        // A railing, a parapet, a window sill: right over it. Never over what hangs from a ceiling.
        let overhead = footing::overhead(block);
        if !overhead && close(footing::RAILING) {
            return over(true).to_vec();
        }
        // With no floor there this is a girder or the top of a wall, and the feet belong onto it.
        let onto = footing::carries(block, n);
        let mut all = vec![];
        if onto {
            all.extend(both(q - n * (depth * 0.5), top));
        }
        // Too thin for feet, or a window too narrow to stand in: down to the ground behind it.
        // From the street that is a balcony. From the balcony it is the street four metres
        // below, and at the edge of the quarter it is nothing at all, so the ground must be
        // close below the edge, or behind a fence at least no lower than the one in front.
        // Otherwise the thing is there to stand in front of. And a body has to fit through
        // between the edge and what is above it.
        let near = !overhead && close(if onto { WINDOW } else { CATCH });
        let gap = bounds(V(behind.0, top, behind.2), LOW);
        if (near || !onto && floor.is_some_and(|y| y > own - 0.5)) && !self.solids.iter().any(|b| b.overlaps(gap)) {
            all.extend(over(close(CATCH)));
        }
        all
    }

    /// Try to climb: `q` is a point on a wall, `n` the direction it faces.
    fn climb(&self, eye: V, q: V, n: V, block: Block, grab: f32) -> Option<Reach> {
        let depth = 2. * block.h.dot(n.abs());
        let behind = q - n * (depth + HUMAN.0 + GAP);
        // Walls are often stacked from several boxes. The upper edge is the
        // first top above the crosshair with space over it.
        let mut tops: Vec<f32> = self
            .solids
            .iter()
            .filter(|b| (b.p.0 - q.0).abs() <= b.h.0 + 0.02 && (b.p.2 - q.2).abs() <= b.h.2 + 0.02)
            .map(|b| b.top())
            .filter(|top| (q.1 - 0.05..=q.1 + grab).contains(top))
            .collect();
        tops.sort_by(f32::total_cmp);
        for top in tops {
            for (p, size) in self.steps(q, n, &block, behind, top, eye.1 - EYES) {
                let me = bounds(p, size);
                if self.solids.iter().chain(&self.people).any(|b| b.overlaps(me)) {
                    continue;
                }
                // The way over the edge has to be open. Glass is not open.
                let face = |up: f32| V(p.0, top.max(p.1) + up, p.2);
                if [size.1 * 1.65, 0.3].iter().any(|up| clear(&self.solids, eye, face(*up))) {
                    return Some(Reach {
                        p,
                        ground: true,
                        low: size == LOW,
                        ledge: Some((V(q.0, top, q.2), n)),
                    });
                }
            }
        }
        None
    }

    /// The climb that a ray leads to, if any. `slack` is how far below an edge
    /// it may touch the wall.
    fn ledge(&self, eye: V, d: V, range: f32, slack: f32) -> Option<Reach> {
        let (t, b) = self.hit(eye, d).filter(|h| h.0 <= range)?;
        let q = eye + d * t;
        let n = b.face(q, d);
        if n.1 == 0. {
            // On low obstacles only the upper half means "climb". The lower
            // half means "stand in front of it", which is how to take cover.
            let foot = self.floor(q + n * (HUMAN.0 + GAP), 0.02);
            let height = foot.map_or(9., |y| b.top() - y);
            return self.climb(eye, q, n, b, slack.min((height * 0.5).max(0.42)));
        }
        if n.1 > 0. {
            return None;
        }
        // Seen from below, a slab's edge is a thin target. Accept a strip of
        // the underside next to it as well.
        for n in [X, X * -1., Z, Z * -1.] {
            let edge = b.p + n * b.h.dot(n.abs());
            let gap = (edge - q).dot(n);
            if gap < 0.8 && (eye - edge).dot(n) > HUMAN.0 && 2. * b.h.1 < slack {
                let lip = q + n * gap;
                if let Some(r) = self.climb(eye, lip, n, b, 2. * b.h.1 + 0.02) {
                    return Some(r);
                }
            }
        }
        None
    }
}

impl Game {
    /// How far a Glitch goes.
    pub fn glitch_range(&self) -> f32 {
        if self.has(Upgrade::Range) { 17. } else { 11. }
    }

    /// Where a Glitch along the current aim would end. `None` means that the
    /// player is already there, or wedged in.
    pub fn reach(&self) -> Option<Reach> {
        let eye = self.eye();
        let d = self.shot();
        let range = self.glitch_range();
        let field = Field::new(self, eye, d, range);
        let first = field.hit(eye, d).filter(|h| h.0 <= range);
        let far = |r: &Reach| (r.p - self.b.p).len() >= SHORTEST;

        // 1. A ledge under the crosshair, or just below it with sky behind.
        let ledge = field.ledge(eye, d, range, 1.1).or_else(|| {
            if first.is_some() {
                return None;
            }
            [0.03, 0.06].iter().find_map(|tilt| {
                field.ledge(eye, (d - Y * *tilt).unit(), range, 0.5)
            })
        });
        if let Some(r) = ledge.filter(far) {
            return Some(r);
        }

        // A pipe or ladder to hold on to (pipes.rs).
        let hold = self.reach_route(eye, d, first.map_or(range, |h| h.0));
        if let Some(p) = hold.filter(|_| self.carry.is_none()) {
            return Some(Reach { p, ground: false, low: false, ledge: None }).filter(far);
        }

        // 2. and 3. The point of aim, or the end of the range.
        let t = first.map_or(range, |h| h.0);
        // Only a shot at a floor may step up onto something next to it.
        let up = match first {
            Some((t, b)) if b.face(eye + d * t, d).1 <= 0. => 0.02,
            _ => CLIMB,
        };
        // Come back towards the player until there's room.
        for i in 0..64 {
            let s = t - i as f32 * 0.25;
            if i > 0 && s < 0.8 {
                break;
            }
            for size in [HUMAN, LOW] {
                let Some((p, ground)) = field.place(eye + d * s, size, up) else {
                    continue;
                };
                // Nobody floats in a crouch.
                if size == LOW && !ground || !clear(&field.solids, eye, p + Y * size.1) {
                    continue;
                }
                let r = Reach { p, ground, low: size == LOW, ledge: None };
                return Some(r).filter(far);
            }
        }
        None
    }

    /// Position of the feet after a Glitch.
    #[cfg(test)]
    pub fn target(&self) -> Option<V> {
        self.reach().map(|r| r.p)
    }

    /// State of the body after a Glitch along the current aim.
    #[cfg(test)]
    pub fn outcome(&self) -> Option<Body> {
        self.reach().map(|r| self.arrival(r))
    }

    /// State of the body right after a Glitch that ends at `r`.
    pub fn arrival(&self, r: Reach) -> Body {
        let mut v = if r.ground { self.b.v.flat() } else { self.b.v };
        if self.has(Upgrade::Momentum) {
            let d = self.dir();
            v = if r.ground { v + d.flat().unit() * 4. } else { v + d * 6. };
        }
        Body { p: r.p, v, ground: r.ground }
    }

    /// Teleport. Returns false if there was nowhere to go.
    pub fn glitch(&mut self) -> bool {
        let Some(reach) = self.reach() else {
            self.say("TOO CLOSE TO GLITCH");
            return false;
        };
        let (from, squat) = (self.b.p, self.low > 0.5);
        let eye = self.eye();
        // Guards who watch the player vanish remember it and will look up.
        for g in &mut self.guards {
            if g.sees {
                g.blinked = true;
            }
        }
        if self.has(Upgrade::Afterimage) {
            self.decoy = Some((from, 4.));
        }
        self.mantle = None;
        self.slide = 0.;
        self.b = self.arrival(reach);
        self.catch_route();
        self.jump_grace = 0.;
        if reach.low {
            self.crouch = true;
            self.low = 1.;
        }
        if reach.ground {
            self.arrive();
        }
        // The body is there at once. Only the picture travels, for less than a
        // fifth of a second, so that the player keeps track of where they went.
        self.warp = (eye - self.eye(), WARP);
        self.flash = 0.2;
        // What the program behind the picture gets to know about it (rift.rs).
        let deed = rift::Deed {
            up: reach.p.1 - from.1,
            roof: reach.p.1 > 5. && self.zone_at(reach.p + Y * 0.5).is_none_or(|z| z.open > 0.5),
            seen: self.guards.iter().any(|g| g.sees),
            air: !reach.ground,
            dark: self.light < 0.2,
            killed: self.tally.kills > 0,
        };
        self.rift.open(self.beat.wrapping_mul(7).wrapping_add(1), reach.p, deed);
        (self.rift.from, self.rift.yaw, self.rift.squat) = (from, self.yaw, squat);
        if !self.has(Upgrade::Silent) {
            self.noise.push((reach.p, 6.));
        }
        // Fragments along the way, for whoever is watching.
        for i in 0..24u32 {
            let t = i as f32 / 24.;
            let r = |k: u32| chance(self.beat + i * 5 + k) - 0.5;
            let p = from.mix(reach.p, t) + V(r(0), 0.4 + 1.2 * (r(1) + 0.5), r(2)) * 0.8;
            self.fx.push((p, V(r(3), r(4), r(5)) * 2., 0.3 + 0.2 * t, 0x67fff1));
        }
        true
    }

    /// How much of the trip the picture still has to make: 1 at the start, 0
    /// when it has caught up with the body.
    pub fn warping(&self) -> f32 {
        (self.warp.1 / WARP).clamp(0., 1.)
    }
    /// How much of the way the camera still has to go, 1 to 0. It hesitates while
    /// the picture tears, shoots through the data and is caught softly.
    pub fn lag(&self) -> f32 {
        let t = (1. - self.warping()).powf(1.2);
        1. - t * t * t * (t * (t * 6. - 15.) + 10.)
    }
    /// The view widens on the way and is back to normal on arrival, 0 to 1.
    pub fn gulp(&self) -> f32 {
        (self.warping() * std::f32::consts::PI).sin().max(0.)
    }
}

/// Seconds the camera takes to follow a Glitch.
const WARP: f32 = 0.18;

#[cfg(test)]
mod tests {
    use super::*;

    /// A square deck with a sheer drop all around it, and nobody about.
    fn deck() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.w = vec![Block::new(V(0., -0.5, 0.), V(6., 0.5, 6.))];
        g.boxes.clear();
        g.guards.clear();
        // These refer to solids of the real level.
        g.doors.clear();
        g.lifts.clear();
        g.slings.clear();
        g.cams.clear();
        g.b = body(O);
        g
    }

    /// Sweep the view from the feet to the zenith. There must be a target all
    /// the way, and it must leap to full range once the aim leaves the deck.
    #[test]
    fn looking_up_goes_from_floor_to_full_range() {
        for third in [false, true] {
            let mut g = deck();
            g.third = third;
            let mut off_the_floor = false;
            for i in 0..=140 {
                g.pitch = -0.75 + i as f32 * 0.015;
                let r = g.reach().unwrap_or_else(|| panic!("blocked at pitch {}", g.pitch));
                let gone = (r.p - g.b.p).len();
                if off_the_floor {
                    assert!(gone > 10.9, "{gone} at pitch {}", g.pitch);
                } else if gone > 7. {
                    // The deck ends 6 m away. No step in between.
                    assert!(gone > 10.9, "{gone} at pitch {}", g.pitch);
                    off_the_floor = true;
                }
            }
            assert!(off_the_floor);
        }
    }

    /// The same sweep on endless ground: level means landing at full range.
    #[test]
    fn level_aim_lands_at_full_range() {
        let mut g = deck();
        g.w = vec![Block::new(V(0., -0.5, 0.), V(60., 0.5, 60.))];
        for pitch in [-0.14, -0.05, 0., 0.02] {
            g.pitch = pitch;
            let r = g.reach().unwrap();
            assert!(r.ground && r.p.1 == 0. && r.p.2 < -10.8, "{pitch}: {r:?}");
        }
        // Looking up a little more leaves the ground.
        g.pitch = 0.1;
        let r = g.reach().unwrap();
        assert!(!r.ground && r.p.1 > 1. && r.p.2 < -10.8, "{r:?}");
    }

    /// Every place of the real level the player might stand in gives a target
    /// for every direction that isn't a wall right in front of them.
    #[test]
    fn nothing_is_blocked_in_the_tower() {
        let mut g = Game::new();
        g.menu = false;
        g.guards.clear();
        let mut asked = 0;
        for post in level().cast.iter().flat_map(|s| &s.route) {
            g.b = body(post.p + Y * 0.01);
            if g.w.iter().any(|b| b.overlaps(bounds(g.b.p, HUMAN))) {
                continue;
            }
            for i in 0..12 {
                g.yaw = i as f32 * std::f32::consts::TAU / 12.;
                for pitch in [-0.5, -0.2, 0., 0.15, 0.5] {
                    g.pitch = pitch;
                    let room = wall(&g.w, g.eye(), g.dir());
                    asked += 1;
                    assert!(
                        room < 1.6 || g.reach().is_some(),
                        "nowhere to go from {:?} yaw {} pitch {pitch}, wall at {room}",
                        g.b.p,
                        g.yaw
                    );
                }
            }
        }
        assert!(asked > 1000);
    }

    #[test]
    fn ledges_are_climbed_and_marked() {
        let aim = |g: &mut Game, p: V| {
            let d = (p - g.eye()).unit();
            g.yaw = d.0.atan2(-d.2);
            g.pitch = d.1.asin();
        };
        // A 4 m wall with a flat roof.
        let mut g = deck();
        g.w.push(Block::new(V(0., 2., -5.), V(4., 2., 2.)));
        aim(&mut g, V(0.5, 3.4, -3.));
        let r = g.reach().unwrap();
        let (lip, face) = r.ledge.expect("a climb");
        assert!(r.ground && r.p.1 == 4. && r.p.2 < -3.3, "{r:?}");
        assert!(face == Z && (lip - V(0.5, 4., -3.)).len() < 0.01, "{lip:?}");
        // Aiming just over the edge still counts.
        aim(&mut g, V(0.5, 4.1, -3.));
        assert!(g.reach().unwrap().ledge.is_some());
        // The middle of the wall doesn't.
        aim(&mut g, V(0.5, 1.6, -3.));
        let r = g.reach().unwrap();
        assert!(r.ledge.is_none() && r.p.2 > -2.7, "{r:?}");
        // A crate: upper half climbs, lower half takes cover.
        g.w[1] = Block::new(V(0., 0.55, -5.), V(0.55, 0.55, 0.55));
        aim(&mut g, V(0., 0.9, -4.45));
        assert!(g.reach().unwrap().p.1 == 1.1);
        aim(&mut g, V(0., 0.3, -4.45));
        assert!(g.reach().unwrap().p.1 == 0.);
        // A slab overhead, seen from below: its underside near the edge works.
        g.w[1] = Block::new(V(0., 4., -5.), V(4., 0.15, 2.));
        aim(&mut g, V(0., 3.85, -3.4));
        let r = g.reach().unwrap();
        assert!(r.ledge.is_some() && (r.p.1 - 4.15).abs() < 0.001, "{r:?}");
    }

    /// From a balcony the mark on its railing used to lead over it, into the street or, at the
    /// edge of the quarter, into the abyss.
    #[test]
    fn a_railing_never_leads_into_the_abyss() {
        let aim = |g: &mut Game, p: V| {
            let d = (p - g.eye()).unit();
            g.yaw = d.0.atan2(-d.2);
            g.pitch = d.1.asin();
        };
        // The railing behind the start, with nothing behind it.
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.b = body(V(-4., 0.02, 19.));
        for i in 0..40 {
            aim(&mut g, V(-14. + i as f32 * 0.6, 0.95, 24.));
            if let Some(r) = g.reach() {
                // Balancing on top of it is allowed.
                assert!(r.ledge.is_none() && r.p.2 < 24., "{r:?}");
            }
        }
        // The gallery of the works: from inside the railing stays in front of the player, from
        // the street it is the way up.
        g.b = body(V(-7.6, 4.02, 6.));
        aim(&mut g, V(-6.5, 4.95, 5.));
        let r = g.reach();
        assert!(r.is_none_or(|r| r.p.0 < -6.5 && (r.p.1 - 4.).abs() < 0.1), "{r:?}");
        g.b = body(V(-1.5, 0.02, 9.));
        g.boxes.clear();
        aim(&mut g, V(-6.45, 4.9, 9.));
        let r = g.reach().unwrap();
        assert!(r.ledge.is_some() && r.p.0 < -6.5 && (r.p.1 - 4.).abs() < 0.1, "{r:?}");
    }

    /// Low spaces are entered in a crouch, and the player stays down there.
    #[test]
    fn low_places_make_the_player_crouch() {
        let mut g = deck();
        // A duct 1.2 m high, on top of a 3 m wall.
        g.w.push(Block::new(V(0., 1.5, -5.), V(4., 1.5, 2.)));
        g.w.push(Block::new(V(0., 4.4, -5.), V(4., 0.2, 2.)));
        let d = (V(0., 2.7, -3.) - g.eye()).unit();
        g.pitch = d.1.asin();
        let r = g.reach().unwrap();
        assert!(r.low && r.p.1 == 3., "{r:?}");
        g.power(0);
        for _ in 0..60 {
            g.tick(1. / 120., &[0; 512]);
            let me = bounds(g.b.p, g.stance());
            assert!(g.crouch && !g.w.iter().any(|b| b.overlaps(me)));
        }
        assert_eq!(g.b.p.1, 3.);
    }
}
