//! What lies around the platform: the neighbouring towers, and everything that
//! ties the platform to them.
//!
//! The mission takes place on one deck, high above the old streets. Bridges with
//! sealed gates, struts and pipes connect it to its neighbours. Except for Lethe
//! House, nobody can enter those buildings, but they are solid: bridges can be stood on, and towers stop
//! bolts and Glitch. This file only says where things are. `city.rs` draws them.
use super::*;

/// The streets end here: [west, east, north, south].
pub const DECK_EDGE: [f32; 4] = [-30., 31., -72., 24.];
/// Nothing is drawn below this height. The haze hides it long before.
pub const DEPTHS: f32 = -110.;

pub struct Tower {
    /// Middle of the footprint, level with the streets.
    pub at: V,
    /// Width, height above the streets, and depth.
    pub size: V,
    /// Which photographed front it has (`city::FRONTS`).
    pub front: usize,
    pub seed: i32,
    /// Next to the platform: gets solid walls and small details.
    pub near: bool,
}
impl Tower {
    /// The tower as stacked boxes, (lowest corner, highest corner), each set
    /// back a little from the one below.
    pub fn tiers(&self) -> Vec<(V, V)> {
        let h = self.size.1;
        if h == 0. {
            // Only the foundation, for a house that somebody else builds.
            let half = self.size * 0.5;
            return vec![(self.at - half + Y * (DEPTHS - 0.6), self.at + half - Y * 0.6)];
        }
        let steps: &[(f32, f32)] = match self.seed % 3 {
            0 => &[(0., 0.58), (1.6, 0.84), (4.4, 1.)],
            1 => &[(0., 0.74), (2.4, 1.)],
            _ => &[(0., 0.42), (1.2, 0.66), (2.8, 0.9), (6., 1.)],
        };
        let mut from = DEPTHS;
        steps
            .iter()
            .map(|&(inset, top)| {
                let half = V(self.size.0 * 0.5 - inset, 0., self.size.2 * 0.5 - inset);
                let low = self.at - half + Y * from;
                from = h * top;
                (low, self.at + half + Y * from)
            })
            .collect()
    }
}

/// A closed bridge along X or Z.
pub struct Span {
    /// Middle of the floor at the end on our side.
    pub a: V,
    /// The same at the wall of the tower.
    pub b: V,
    pub wide: f32,
    pub tall: f32,
    /// Starts at the edge of the streets with a sealed gate. The others leave
    /// from the walls of the headquarters.
    pub gate: bool,
    /// Not sealed: the way to Lethe House. level/homes.rs builds that one.
    pub open: bool,
}
impl Span {
    /// Direction away from the platform.
    pub fn along(&self) -> V {
        (self.b - self.a).unit()
    }
    /// The horizontal direction across it.
    pub fn across(&self) -> V {
        let d = self.along();
        V(-d.2, 0., d.0)
    }
    pub fn solid(&self) -> Block {
        let half = self.across().abs() * (self.wide * 0.5);
        let (low, high) = (self.a - half - Y * 0.5, self.b + half + Y * self.tall);
        Block { p: (low + high) * 0.5, h: (high - low).abs() * 0.5, kind: Kind::City }
    }
}

pub fn spans() -> Vec<Span> {
    let [west, east, north, south] = DECK_EDGE;
    let gate = |a: V, b: V| Span { a, b, wide: 4.4, tall: 3.5, gate: true, open: false };
    let tube = |a: V, b: V| Span { a, b, wide: 3.2, tall: 2.9, gate: false, open: false };
    vec![
        gate(V(2., 0., south), V(2., 0., 40.)),
        Span { open: true, ..gate(V(east, 0., -25.), V(44., 0., -25.)) },
        gate(V(west, 0., -50.), V(-46., 0., -50.)),
        gate(V(24.5, 0., north), V(24.5, 0., -88.)),
        tube(V(18., 20.2, -60.), V(46., 20.2, -60.)),
        tube(V(-18., 10.2, -46.), V(-46., 10.2, -46.)),
    ]
}

/// Repeatable random number from 0 to 1.
fn chance(i: i32) -> f32 {
    ((i as f32 * 91.7).sin() * 4371.3).fract().abs()
}

/// All towers, nearest first.
pub fn towers() -> Vec<Tower> {
    let mut all = Vec::new();
    // The ring around the platform is laid out by hand: x, z, width, depth,
    // height, front.
    for (i, (x, z, w, d, h, front)) in [
        // West
        (-57., 12., 22., 26., 88., 2),
        (-59., -18., 26., 22., 62., 0),
        (-56., -45., 20., 24., 118., 5),
        (-60., -74., 28., 24., 80., 3),
        // East
        (57., 15., 22., 24., 104., 6),
        (69.5, -24., 11., 37., 86., 3), // rises behind Lethe House
        (57., -61., 22., 26., 126., 0),
        // South, behind the place where the mission starts
        (-28., 53., 26., 26., 76., 4),
        (2., 54., 24., 28., 112., 1),
        (31., 52., 24., 24., 66., 2),
        // North, behind the headquarters
        (-27., -101., 26., 26., 98., 1),
        (3., -102., 24., 28., 70., 6),
        (31., -101., 24., 26., 122., 4),
        // Corners
        (-62., 46., 28., 28., 124., 7),
        (63., 48., 28., 28., 92., 5),
        (-64., -106., 28., 28., 132., 0),
        (64., -100., 28., 28., 84., 7),
    ]
    .into_iter()
    .enumerate()
    {
        all.push(Tower { at: V(x, 0., z), size: V(w, h, d), front, seed: i as i32, near: true });
    }
    // What Lethe House stands on.
    all.push(Tower { at: V(53.6, 0., -24.), size: V(20.4, 0., 37.), front: 3, seed: 40, near: true });
    // Behind them the city goes on, taller with distance.
    let middle = V(0., 0., -24.);
    let mut tries = 0;
    while all.len() < 92 && tries < 4000 {
        tries += 1;
        let r = |k: i32| chance(tries * 7 + k);
        let (turn, far) = (r(0) * std::f32::consts::TAU, 88. + r(1).sqrt() * 122.);
        let at = middle + V(turn.sin() * far, 0., turn.cos() * far);
        let size = V(20. + r(2) * 16., 60. + r(3) * 90. + (far - 88.) * 0.35, 20. + r(4) * 16.);
        let apart = |t: &Tower| {
            (t.at.0 - at.0).abs() > (t.size.0 + size.0) * 0.5 + 5.
                || (t.at.2 - at.2).abs() > (t.size.2 + size.2) * 0.5 + 5.
        };
        if all.iter().all(apart) {
            all.push(Tower { at, size, front: (r(5) * 7.99) as usize, seed: tries, near: false });
        }
    }
    all.sort_by(|a, b| (a.at - middle).len().total_cmp(&(b.at - middle).len()));
    all
}

/// Everything out there that can be bumped into.
pub fn solids() -> Vec<Block> {
    let boxes = towers().into_iter().filter(|t| t.near).flat_map(|t| t.tiers());
    boxes
        .map(|(low, high)| Block { p: (low + high) * 0.5, h: (high - low) * 0.5, kind: Kind::City })
        .chain(spans().iter().filter(|s| !s.open).map(Span::solid))
        .collect()
}

/// Stretches of railing along the edge of the streets, with gaps at the gates.
pub fn railings() -> Vec<(V, V)> {
    let [west, east, north, south] = DECK_EDGE;
    let gates: Vec<_> = spans().into_iter().filter(|s| s.gate).collect();
    let mut out = Vec::new();
    // Behind the headquarters there is no street, only its wall.
    for (a, b) in [
        (V(west, 0., south), V(east, 0., south)),
        (V(west, 0., north), V(west, 0., south)),
        (V(east, 0., north), V(east, 0., south)),
        (V(west, 0., north), V(-18., 0., north)),
        (V(18., 0., north), V(east, 0., north)),
    ] {
        let along = (b - a).unit();
        let mut cuts: Vec<(f32, f32)> = gates
            .iter()
            .filter(|g| (g.a - a).dot(g.along()).abs() < 0.1 && g.along().dot(along).abs() < 0.1)
            .map(|g| ((g.a - a).dot(along), g.wide * 0.5 + 0.3))
            .filter(|(at, _)| *at > 0. && *at < (b - a).len())
            .collect();
        cuts.sort_by(|p, q| p.0.total_cmp(&q.0));
        let mut from = 0.;
        for (at, half) in cuts.into_iter().chain([((b - a).len(), 0.)]) {
            // Sections of at most six metres, so that each is lit on its own.
            let n = ((at - half - from) / 6.).ceil().max(1.);
            let step = (at - half - from) / n;
            for i in 0..n as i32 {
                let p = a + along * (from + step * i as f32);
                out.push((p, p + along * step));
            }
            from = at + half;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bridges_end_at_towers() {
        let towers = towers();
        for s in spans().into_iter().filter(|s| !s.open) {
            let inside = s.b + s.along() * 0.5 + Y;
            let hit = towers.iter().filter(|t| t.near).flat_map(|t| t.tiers()).any(|(low, high)| {
                Block { p: (low + high) * 0.5, h: (high - low) * 0.5, kind: Kind::City }.holds(inside)
            });
            assert!(hit, "bridge at {:?} ends in the air at {:?}", s.a, s.b);
        }
    }
    #[test]
    fn towers_keep_clear_of_the_platform_and_each_other() {
        let [west, east, north, south] = DECK_EDGE;
        let towers = towers();
        assert!(towers.len() > 60, "only {} towers fit", towers.len());
        for (i, t) in towers.iter().enumerate() {
            let (hx, hz) = (t.size.0 * 0.5, t.size.2 * 0.5);
            let clear = t.at.0 + hx < west - 12. || t.at.0 - hx > east + 12.
                || t.at.2 + hz < north - 12. || t.at.2 - hz > south + 12.;
            assert!(clear, "tower at {:?} crowds the platform", t.at);
            for o in &towers[..i] {
                let apart = (t.at.0 - o.at.0).abs() >= hx + o.size.0 * 0.5
                    || (t.at.2 - o.at.2).abs() >= hz + o.size.2 * 0.5;
                assert!(apart, "towers at {:?} and {:?} overlap", t.at, o.at);
            }
        }
    }
    #[test]
    fn railings_leave_the_gates_open() {
        let gates: Vec<_> = spans().into_iter().filter(|s| s.gate).collect();
        let rails = railings();
        assert!(rails.len() > 30);
        for g in gates {
            for (a, b) in &rails {
                let mid = (*a + *b) * 0.5;
                assert!((mid - g.a).len() > (*b - *a).len() * 0.5 + g.wide * 0.5, "rail across the gate at {:?}", g.a);
            }
        }
    }
}
