//! Navigation graph, generated from the solids so it always matches the level.
//!
//! A grid with one-metre spacing is laid over the map. Wherever a grid point has
//! floor below and headroom above, it becomes a node; there can be several per
//! point, one for each storey. Neighbouring nodes are linked if a person could
//! actually walk between them, including up stairs. Doors, lifts and breakable
//! grilles are ignored: characters open doors on their way.
//!
//! `path` finds a route with A* and then removes unnecessary corners.
use super::*;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

/// Side length of the map squares used to look up nearby solids quickly.
const CELL: f32 = 3.;
/// Half width kept clear around a path. Slightly wider than a body, so that
/// followers do not catch on corners.
const GIRTH: f32 = 0.36;
/// Largest height change that can be walked without jumping.
const RISE: f32 = 0.45;
/// A step across something knee-high counts as if it were this much longer, in centimetres.
const DETOUR: u32 = 800;

#[derive(Default)]
pub struct Nav {
    /// Standing positions.
    pub nodes: Vec<V>,
    /// Walkable neighbours of each node.
    links: Vec<Vec<u32>>,
    /// Which of them lead across a low table or a box: one bit for each neighbour.
    stubs: Vec<u32>,
    /// Nodes with the same number can reach each other.
    island: Vec<u32>,
    /// Nodes per grid column, for quick lookups by position.
    columns: HashMap<(i32, i32), Vec<u32>>,
    /// Static solids by map square.
    solids: HashMap<(i32, i32), Vec<Block>>,
    /// The same once more by height, for questions about one storey: in a tower a square
    /// holds the walls of all storeys, and a way is asked about one of them.
    layers: HashMap<(i32, i32, i32), Vec<Block>>,
}
/// Height of a layer, and how far above and below it a solid still belongs to it. That is
/// more than a body is tall, so whoever asks about a height finds everything that can touch
/// somebody standing there.
const LAYER: f32 = 3.;
const BEYOND: f32 = 2.6;
fn layer(y: f32) -> i32 {
    (y / LAYER).floor() as i32
}

fn square(x: f32) -> i32 {
    (x / CELL).floor() as i32
}

impl Nav {
    pub fn build(blocks: &[Block]) -> Self {
        let mut nav = Self::default();
        let (mut min, mut max) = (V(1e9, 0., 1e9), V(-1e9, 0., -1e9));
        for b in blocks {
            if matches!(b.kind, Kind::Door | Kind::Vault | Kind::Lift | Kind::Vent | Kind::City) {
                continue;
            }
            min = V(min.0.min(b.p.0 - b.h.0), 0., min.2.min(b.p.2 - b.h.2));
            max = V(max.0.max(b.p.0 + b.h.0), 0., max.2.max(b.p.2 + b.h.2));
            // Register the solid in every square it could influence.
            for i in square(b.p.0 - b.h.0 - 0.5)..=square(b.p.0 + b.h.0 + 0.5) {
                for j in square(b.p.2 - b.h.2 - 0.5)..=square(b.p.2 + b.h.2 + 0.5) {
                    nav.solids.entry((i, j)).or_default().push(*b);
                    for k in layer(b.p.1 - b.h.1 - BEYOND)..=layer(b.top() + BEYOND) {
                        nav.layers.entry((i, j, k)).or_default().push(*b);
                    }
                }
            }
        }
        for x in min.0.ceil() as i32..=max.0.floor() as i32 {
            for z in min.2.ceil() as i32..=max.2.floor() as i32 {
                for y in nav.floors(x as f32, z as f32) {
                    let p = V(x as f32, y, z as f32);
                    // Half in a low table? Then rather a little beside it.
                    let beside = |(dx, dz): (f32, f32)| {
                        let q = p + V(dx, 0., dz);
                        let firm = nav.floors(q.0, q.2).iter().any(|f| (f - y).abs() < 0.02);
                        (firm && nav.free(q) && !nav.stubbed(q, q)).then_some(q)
                    };
                    let better = if nav.stubbed(p, p) { [(0.3, 0.), (-0.3, 0.), (0., 0.3), (0., -0.3)].into_iter().find_map(beside) } else { None };
                    let p = better.unwrap_or(p);
                    if nav.free(p) {
                        nav.columns
                            .entry((x, z))
                            .or_default()
                            .push(nav.nodes.len() as u32);
                        nav.nodes.push(p);
                    }
                }
            }
        }
        nav.links = (0..nav.nodes.len())
            .map(|i| {
                let p = nav.nodes[i];
                let mut out = Vec::new();
                for (dx, dz) in [(1, 0), (0, 1), (-1, 0), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                    let key = (p.0.round() as i32 + dx, p.2.round() as i32 + dz);
                    for &j in nav.columns.get(&key).into_iter().flatten() {
                        let q = nav.nodes[j as usize];
                        if (q.1 - p.1).abs() < 1.3 && nav.walkable(p, q) {
                            out.push(j);
                        }
                    }
                }
                out
            })
            .collect();
        nav.stubs = (0..nav.nodes.len())
            .map(|i| nav.links[i].iter().enumerate().fold(0, |all, (k, &j)| all | (nav.stubbed(nav.nodes[i], nav.nodes[j as usize]) as u32) << k.min(31)))
            .collect();
        nav.label();
        nav
    }

    /// Number the connected regions, so hopeless searches can be refused early.
    fn label(&mut self) {
        self.island = vec![u32::MAX; self.nodes.len()];
        for start in 0..self.nodes.len() {
            if self.island[start] != u32::MAX {
                continue;
            }
            let mut open = vec![start as u32];
            self.island[start] = start as u32;
            while let Some(i) = open.pop() {
                for &j in &self.links[i as usize] {
                    if self.island[j as usize] == u32::MAX {
                        self.island[j as usize] = start as u32;
                        open.push(j);
                    }
                }
            }
        }
    }

    fn around(&self, x: f32, z: f32) -> &[Block] {
        self.solids
            .get(&(square(x), square(z)))
            .map_or(&[], |v| v.as_slice())
    }

    /// The solids around a place that reach to within `BEYOND` of its height, in the order of `around`.
    fn near(&self, p: V) -> &[Block] {
        self.layers.get(&(square(p.0), square(p.2), layer(p.1))).map_or(&[], |v| v.as_slice())
    }

    /// Heights of every walkable surface under the point (x, z). The small margin
    /// matters: a point exactly on the seam between two tiles belongs to both.
    fn floors(&self, x: f32, z: f32) -> Vec<f32> {
        let here: Vec<&Block> = self
            .around(x, z)
            .iter()
            .filter(|b| (x - b.p.0).abs() < b.h.0 + 0.01 && (z - b.p.2).abs() < b.h.2 + 0.01)
            .collect();
        let mut out: Vec<f32> = here
            .iter()
            .filter(|b| b.kind.floor())
            .map(|b| b.top())
            // The top of a wall that ends inside the slab above is no floor.
            .filter(|y| {
                !here
                    .iter()
                    .any(|c| c.p.1 - c.h.1 < y + 0.05 && c.top() > y + 0.05)
            })
            .collect();
        out.sort_by(f32::total_cmp);
        out.dedup_by(|a, b| (*a - *b).abs() < 0.02);
        out
    }

    /// The highest of [`Nav::floors`] within one step of the height `y`. The same answer, but
    /// without a list that has to be made, sorted and thrown away: a long way through the
    /// tower asks this twenty thousand times, and that was a millisecond and a half in one
    /// step of the game whenever a single guard set out from the bridge to the lobby.
    fn next_floor(&self, x: f32, z: f32, y: f32) -> Option<f32> {
        let careful = || self.floors(x, z).into_iter().filter(|f| (*f - y).abs() <= RISE).max_by(f32::total_cmp);
        // Everything that stands at this spot, at any height. More than there is room for here
        // is not found anywhere in this town: then the careful way answers.
        let mut here = [(0f32, 0f32, false); 24];
        let mut m = 0;
        for b in self.near(V(x, y, z)) {
            if (x - b.p.0).abs() < b.h.0 + 0.01 && (z - b.p.2).abs() < b.h.2 + 0.01 {
                if m == here.len() {
                    return careful();
                }
                here[m] = (b.p.1 - b.h.1, b.top(), b.kind.floor());
                m += 1;
            }
        }
        let here = &here[..m];
        let mut tops = [0f32; 24];
        let mut n = 0;
        for &(_, top, floor) in here {
            // The top of a wall that ends inside the slab above is no floor.
            if floor && !here.iter().any(|c| c.0 < top + 0.05 && c.1 > top + 0.05) {
                tops[n] = top;
                n += 1;
            }
        }
        let tops = &mut tops[..n];
        tops.sort_unstable_by(f32::total_cmp);
        // Tops within two centimetres are one floor, the lowest of them, as in `floors`.
        let (mut best, mut kept) = (None, f32::NAN);
        for (k, top) in tops.iter().enumerate() {
            if k > 0 && (*top - kept).abs() < 0.02 {
                continue;
            }
            kept = *top;
            if (kept - y).abs() <= RISE {
                best = Some(kept);
            }
        }
        best
    }

    /// Height of the floor under the point `p`, if there is one within reach of a
    /// foot: a stair up or a stair and a half down. For drawing only, and called a
    /// lot, so it skips the finer points of [`Nav::floors`].
    pub fn ground(&self, p: V) -> Option<f32> {
        self.ground_within(p, 0.4, 0.32)
    }
    /// The same, as far below `p` and as far above it as you like.
    pub fn ground_within(&self, p: V, down: f32, up: f32) -> Option<f32> {
        self.around(p.0, p.2)
            .iter()
            .filter(|b| (p.0 - b.p.0).abs() < b.h.0 && (p.2 - b.p.2).abs() < b.h.2 && b.kind.floor())
            .map(|b| b.top())
            .filter(|y| (p.1 - down..p.1 + up).contains(y))
            .max_by(f32::total_cmp)
    }

    /// How far it is from `p` to something solid in the direction `d`, in metres, at most `far`.
    /// In steps of a hand's breadth and only for things that never move: for drawing.
    pub fn space(&self, p: V, d: V, far: f32) -> f32 {
        let mut t = 0.3;
        while t < far {
            let q = p + d * t;
            let inside = |b: &Block| (q.0 - b.p.0).abs() < b.h.0 && (q.1 - b.p.1).abs() < b.h.1 && (q.2 - b.p.2).abs() < b.h.2;
            if self.around(q.0, q.2).iter().any(inside) {
                return t;
            }
            t += 0.08;
        }
        far
    }

    /// Room for a standing person? The lowest half metre is ignored because on
    /// stairs it always intersects the next tread.
    fn free(&self, p: V) -> bool {
        let body = Block {
            p: p + Y * 1.12,
            h: V(GIRTH, 0.62, GIRTH),
            kind: Kind::Body,
        };
        !self.near(p).iter().any(|b| b.overlaps(body))
    }

    /// Can someone walk in a straight line from `a` and end up at `b`?
    pub fn walkable(&self, a: V, b: V) -> bool {
        let flat = (b - a).flat();
        let n = (flat.len() / 0.2).ceil().max(1.) as i32;
        let mut y = a.1;
        for i in 1..=n {
            let q = a + flat * (i as f32 / n as f32);
            // Follow the ground: the highest surface within one step of the feet.
            let Some(next) = self.next_floor(q.0, q.2, y) else {
                return false;
            };
            y = next;
            if !self.free(V(q.0, y, q.2)) {
                return false;
            }
        }
        (y - b.1).abs() < 0.3
    }

    /// Is there something on the straight way that is too high for a step and too low to be in the
    /// way of a body as `free` sees it? A low table on a terrace held up everybody who
    /// searched there, because on the map it was not there. It does not close a way, as some
    /// kitchens are full of such things, but any other way is better.
    fn stubbed(&self, a: V, b: V) -> bool {
        let n = ((b - a).flat().len() / 0.25).ceil().max(1.) as i32;
        (0..=n).any(|i| {
            let p = a + (b - a) * (i as f32 / n as f32);
            let shins = Block { p: p + Y * (CLIMB + 0.5) * 0.5, h: V(HUMAN.0, (0.5 - CLIMB) * 0.5, HUMAN.2), kind: Kind::Body };
            self.near(p).iter().any(|b| !b.kind.floor() && b.overlaps(shins))
        })
    }

    /// Closest node on the same storey as `p`.
    pub fn nearest(&self, p: V) -> Option<usize> {
        let (x, z) = (p.0.round() as i32, p.2.round() as i32);
        let mut best = None;
        let mut score = f32::MAX;
        for r in 0i32..=3 {
            for i in -r..=r {
                for j in -r..=r {
                    if i.abs().max(j.abs()) != r {
                        continue;
                    }
                    for &n in self.columns.get(&(x + i, z + j)).into_iter().flatten() {
                        let d = self.nodes[n as usize] - p;
                        // Height differences count triple: a node one floor up
                        // is close on the map but far away on foot.
                        let cost = d.flat().len() + d.1.abs() * 3.;
                        if d.1.abs() < 1.6 && cost < score {
                            score = cost;
                            best = Some(n as usize);
                        }
                    }
                }
            }
            // One extra ring after the first hit is enough to find the closest.
            if best.is_some() && r > 0 {
                break;
            }
        }
        best
    }

    /// Places to stand on the same floor, less than `far` metres to each side of `p`.
    pub fn beside(&self, p: V, far: i32) -> Vec<V> {
        let (x, z) = (p.0.round() as i32, p.2.round() as i32);
        let all = (-far..=far).flat_map(|i| (-far..=far).map(move |j| (x + i, z + j)));
        all.filter_map(|key| self.columns.get(&key)).flatten().map(|&n| self.nodes[n as usize]).filter(|q| (q.1 - p.1).abs() < 0.6).collect()
    }
    /// Where stairs begin and end: the flat ground at both ends of every flight that is worth
    /// the name.
    pub fn landings(&self) -> Vec<V> {
        let steep = |i: usize| self.links[i].iter().any(|&j| (self.nodes[i].1 - self.nodes[j as usize].1).abs() > 0.2);
        let mut done = vec![false; self.nodes.len()];
        let mut out: Vec<V> = Vec::new();
        for start in 0..self.nodes.len() {
            if done[start] || !steep(start) {
                continue;
            }
            // One flight: everything steep that hangs together, and the level places next to it.
            let (mut open, mut ends, mut low, mut high) = (vec![start], Vec::new(), f32::MAX, f32::MIN);
            done[start] = true;
            while let Some(i) = open.pop() {
                (low, high) = (low.min(self.nodes[i].1), high.max(self.nodes[i].1));
                for &j in &self.links[i] {
                    let j = j as usize;
                    if !steep(j) {
                        ends.push(self.nodes[j]);
                    } else if !done[j] {
                        done[j] = true;
                        open.push(j);
                    }
                }
            }
            if high - low < 1.5 {
                continue;
            }
            for p in ends {
                if out.iter().all(|q| (*q - p).len() > 2.6) {
                    out.push(p);
                }
            }
        }
        out
    }

    /// Every place where somebody can stand, with the number of its region. Two places
    /// are connected if they have the same number. `dev/plan -n` draws it.
    pub fn regions(&self) -> impl Iterator<Item = (V, u32)> + '_ {
        self.nodes.iter().copied().zip(self.island.iter().copied())
    }
    /// The closest somebody at `from` gets to `to` on foot. Tells whoever builds a place
    /// where a way breaks off.
    pub fn closest(&self, from: V, to: V) -> Option<V> {
        let home = self.island[self.nearest(from)?];
        let reach = self.regions().filter(|r| r.1 == home).map(|r| r.0);
        reach.min_by(|a, b| (*a - to).len().total_cmp(&(*b - to).len()))
    }
    /// Can someone at `a` reach `b` on foot at all?
    pub fn connected(&self, a: V, b: V) -> bool {
        match (self.nearest(a), self.nearest(b)) {
            (Some(i), Some(j)) => self.island[i] == self.island[j],
            _ => false,
        }
    }

    /// Waypoints from `from` to `to`, or nothing if there is no way.
    pub fn path(&self, from: V, to: V) -> Option<Vec<V>> {
        self.path_around(from, to, &[])
    }
    /// The same, but not through any of these places (middle and radius).
    pub fn path_around(&self, from: V, to: V, shun: &[(V, f32)]) -> Option<Vec<V>> {
        self.path_within(from, to, shun, 1e6)
    }
    /// The same, for whoever does not want to walk more than `most` metres. Finding out that there is
    /// no such way is quick, while otherwise the whole town would have to be looked through.
    pub fn path_within(&self, from: V, to: V, shun: &[(V, f32)], most: f32) -> Option<Vec<V>> {
        let most = (most * 100.) as u32;
        // Whoever stands too close already may still walk away.
        let shun: Vec<(V, f32)> = shun.iter().copied().filter(|(p, r)| (from - *p).flat().len() >= *r).collect();
        let bad = |q: V| shun.iter().any(|(p, r)| (q.1 - p.1).abs() < 1.2 && (q - *p).flat().len() < *r);
        let (start, goal) = (self.nearest(from)?, self.nearest(to)?);
        if self.island[start] != self.island[goal] {
            return None;
        }
        // A*: always continue from the node with the lowest cost so far plus
        // straight-line distance still to go. Costs are in whole centimetres,
        // because the heap needs numbers with a total order.
        let guess = |i: usize| ((self.nodes[i] - self.nodes[goal]).len() * 100.) as u32;
        // For every node the cost so far and the node before it. A plain list: when an alarm
        // sends thirty people off in the same moment, looking things up in a hash map
        // instead made the picture stand still for several hundredths of a second.
        const FAR: u32 = u32::MAX;
        let mut cost = vec![(FAR, 0u32); self.nodes.len()];
        let mut open = BinaryHeap::new();
        cost[start] = (0, start as u32);
        open.push(Reverse((guess(start), start as u32)));
        while let Some(Reverse((estimate, i))) = open.pop() {
            if i as usize == goal {
                break;
            }
            let so_far = cost[i as usize].0;
            // A cheaper way here was found after this entry was queued.
            if estimate > so_far + guess(i as usize) {
                continue;
            }
            let stubs = self.stubs[i as usize];
            for (k, &j) in self.links[i as usize].iter().enumerate() {
                let hop = (self.nodes[i as usize] - self.nodes[j as usize]).len() * 100.;
                let next = so_far + hop as u32 + if stubs >> k.min(31) & 1 == 1 { DETOUR } else { 0 };
                // Obstacles last: there are many of them, and most ways are no shorter.
                if next < cost[j as usize].0 && next + guess(j as usize) <= most && !bad(self.nodes[j as usize]) {
                    cost[j as usize] = (next, i);
                    open.push(Reverse((next + guess(j as usize), j)));
                }
            }
        }
        if cost[goal].0 == FAR {
            return None;
        }
        // Walk back from the goal, then reverse.
        let mut route = vec![goal];
        while *route.last()? != start {
            route.push(cost[*route.last()?].1 as usize);
        }
        route.reverse();
        Some(self.smooth(from, to, &route, &bad))
    }

    /// Skip every waypoint that can be bypassed in a straight line.
    fn smooth(&self, from: V, to: V, route: &[usize], bad: &dyn Fn(V) -> bool) -> Vec<V> {
        let mut points: Vec<V> = route.iter().map(|&i| self.nodes[i]).collect();
        let last = *points.last().unwrap();
        // Finish at the exact destination when it is right beside the last node.
        if (to - last).len() < 1.6 && self.walkable(last, to) {
            points.push(to);
        }
        let mut out = Vec::new();
        let mut at = from;
        let mut i = 0;
        while i < points.len() {
            // Look ahead at most 12 points. That bounds the cost of long routes.
            let far = (i..points.len().min(i + 12))
                .rev()
                .find(|&j| {
                    let straight = || (1..8).all(|k| !bad(at + (points[j] - at) * (k as f32 / 8.)));
                    j == i || straight() && self.walkable(at, points[j]) && !self.stubbed(at, points[j])
                })
                .unwrap_or(i);
            at = points[far];
            out.push(at);
            i = far + 1;
        }
        out
    }

    /// Places between `near` and `far` metres from `p` with a way of at most `walk` metres, for
    /// whoever searches or runs away. The storey above is close by in a straight line, and
    /// still a long way up the stairs.
    pub fn ring(&self, p: V, near: f32, far: f32, walk: f32) -> Vec<V> {
        let Some(home) = self.nearest(p) else {
            return Vec::new();
        };
        // Spread out from here, step by step, and take the shorter way where two meet. When a
        // shot falls in the market forty people ask this in the same moment, so the ways are
        // kept in a plain list with a place for every node.
        let mut ways = vec![f32::INFINITY; self.nodes.len()];
        ways[home] = 0.;
        let mut open = VecDeque::from([home as u32]);
        while let Some(i) = open.pop_front() {
            let so_far = ways[i as usize];
            for &j in &self.links[i as usize] {
                let way = so_far + (self.nodes[i as usize] - self.nodes[j as usize]).len();
                if way <= walk && way < ways[j as usize] - 0.01 {
                    ways[j as usize] = way;
                    open.push_back(j);
                }
            }
        }
        // Always in the same order, so that the same game goes the same way.
        let found = (0..ways.len()).filter(|&n| ways[n].is_finite());
        found.map(|n| self.nodes[n]).filter(|q| (near..=far).contains(&(*q - p).len())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    impl Nav {
        /// `walkable` and `stubbed` as they were before the layers: every question goes to
        /// all solids of the square and makes a sorted list of the floors.
        fn walkable_slowly(&self, a: V, b: V) -> bool {
            let flat = (b - a).flat();
            let n = (flat.len() / 0.2).ceil().max(1.) as i32;
            let mut y = a.1;
            for i in 1..=n {
                let q = a + flat * (i as f32 / n as f32);
                let Some(next) = self.floors(q.0, q.2).into_iter().filter(|f| (*f - y).abs() <= RISE).max_by(f32::total_cmp) else {
                    return false;
                };
                y = next;
                let body = Block { p: V(q.0, y, q.2) + Y * 1.12, h: V(GIRTH, 0.62, GIRTH), kind: Kind::Body };
                if self.around(q.0, q.2).iter().any(|b| b.overlaps(body)) {
                    return false;
                }
            }
            (y - b.1).abs() < 0.3
        }
        fn stubbed_slowly(&self, a: V, b: V) -> bool {
            let n = ((b - a).flat().len() / 0.25).ceil().max(1.) as i32;
            (0..=n).any(|i| {
                let p = a + (b - a) * (i as f32 / n as f32);
                let shins = Block { p: p + Y * (CLIMB + 0.5) * 0.5, h: V(HUMAN.0, (0.5 - CLIMB) * 0.5, HUMAN.2), kind: Kind::Body };
                self.around(p.0, p.2).iter().any(|b| !b.kind.floor() && b.overlaps(shins))
            })
        }
    }
    #[test]
    fn the_quick_look_at_one_storey_walks_exactly_where_the_look_at_all_of_them_did() {
        let nav = &level().nav;
        let (mut yes, mut no) = (0, 0);
        // Every neighbour, and from every seventh place eleven more at random up to 14 m away,
        // as `smooth` asks. Most of those are not walkable, and both have to say so.
        for (i, a) in nav.nodes.iter().enumerate() {
            let mut others: Vec<V> = nav.links[i].iter().map(|j| nav.nodes[*j as usize]).collect();
            if i % 7 == 0 {
                others.extend((0..11).map(|k| {
                    let turn = (i * 13 + k * 29) as f32;
                    *a + V(turn.sin(), 0., turn.cos()) * (1. + (k as f32) * 1.2) + Y * [0., 0., 0.3, -0.3, 1.][k % 5]
                }));
            }
            for b in others {
                let walks = nav.walkable(*a, b);
                assert_eq!(walks, nav.walkable_slowly(*a, b), "{a:?} to {b:?}");
                assert_eq!(nav.stubbed(*a, b), nav.stubbed_slowly(*a, b), "{a:?} to {b:?}");
                if walks { yes += 1 } else { no += 1 }
            }
        }
        assert!(yes > 20000 && no > 5000, "{yes} ways that can be walked and {no} that cannot");
    }
    #[test]
    fn every_patrol_can_be_walked() {
        let l = level();
        for s in &l.cast {
            if matches!(s.role, Role::Drone | Role::Turret) {
                continue;
            }
            for (i, a) in s.route.iter().enumerate() {
                let b = s.route[(i + 1) % s.route.len()];
                let path = l.nav.path(a.p, b.p);
                assert!(path.is_some(), "{:?} {:?} -> {:?}", s.role, a.p, b.p);
                let end = *path.unwrap().last().unwrap();
                assert!((end - b.p).len() < 1.2, "{:?} stops at {:?}, not {:?}", s.role, end, b.p);
            }
        }
    }
    /// On the roof at 12 m a crate stands one metre from a post, exactly between it and the
    /// other one. The guard there used to walk against it for the rest of the night.
    #[test]
    fn a_crate_beside_a_post_does_not_stop_a_patrol() {
        let l = level();
        let beside = |c: V, p: V| (c - p).flat().len() < 1.2 && (c.1 - p.1).abs() < 1.;
        let round = l.cast.iter().position(|s| s.role == Role::Guard && s.route.len() == 2 && s.route.iter().any(|p| l.boxes.iter().any(|c| beside(*c, p.p))));
        let round = round.expect("somebody has a crate beside a post");
        let mut g = Game::new();
        g.menu = false;
        g.guards.retain(|b| b.spawn == 0 || b.spawn == round);
        g.b = body(START + Y * 0.02);
        let (mut visits, mut last) = (0, 9);
        for _ in 0..120 * 40 {
            g.tick(1. / 120., &[0; 512]);
            let here = l.cast[round].route.iter().position(|p| (g.guards[1].b.p - p.p).flat().len() < 0.5);
            if let Some(post) = here.filter(|post| *post != last) {
                (visits, last) = (visits + 1, post);
            }
        }
        assert!(visits >= 4, "only {visits} posts in 40 seconds, now at {:?}", g.guards[1].b.p);
    }
    /// Who does not come back to every post of the round, although nothing disturbs them?
    /// `cargo test --release -- --ignored --nocapture who_is_stuck`
    #[test]
    #[ignore = "a search, takes a while"]
    fn who_is_stuck() {
        let l = level();
        let mut g = Game::new();
        g.menu = false;
        g.toggle_unseen();
        g.b = body(START + Y * 0.02);
        let mut last: Vec<Vec<f32>> = g.guards.iter().map(|b| vec![0.; l.cast[b.spawn].route.len()]).collect();
        let long = 420;
        for step in 0..120 * long {
            g.tick(1. / 120., &[0; 512]);
            for (i, b) in g.guards.iter().enumerate() {
                for (n, p) in l.cast[b.spawn].route.iter().enumerate() {
                    if (b.b.p - p.p).flat().len() < 0.9 && (b.b.p.1 - p.p.1).abs() < 1.5 {
                        last[i][n] = step as f32 / 120.;
                    }
                }
            }
        }
        for (i, b) in g.guards.iter().enumerate() {
            let route = &l.cast[b.spawn].route;
            if last[i].iter().any(|t| *t < long as f32 - 200.) {
                println!("{:?} at {:?}, {:?}: posts {:?} seen last at {:.0?}", b.role, b.b.p, b.mind, route.iter().map(|p| p.p).collect::<Vec<_>>(), last[i]);
            }
        }
    }
    /// The terrace of the noodle shop is six metres from the street in front of it, and yet a
    /// long way off, because its stairs are behind the house.
    #[test]
    fn places_to_search_are_near_on_foot() {
        let n = &level().nav;
        let here = V(4., 0., 13.);
        let long = |q: &V| {
            let mut at = here;
            n.path(here, *q).unwrap().iter().map(|p| (*p - std::mem::replace(&mut at, *p)).len()).sum::<f32>()
        };
        let near = n.ring(here, 3., 12., 19.);
        assert!(near.len() > 60, "{}", near.len());
        assert!(near.iter().all(|q| (3. ..=12.).contains(&(*q - here).len()) && long(q) < 19.5));
        let terrace = |all: &[V]| all.iter().any(|q| (*q - V(8., 4., 15.)).len() < 0.8);
        assert!(!terrace(&near) && terrace(&n.ring(here, 3., 12., 40.)));
    }
    #[test]
    fn stairs_connect_the_undercity_to_the_roof() {
        let n = &level().nav;
        let street = V(-26., 0., 15.);
        for goal in [
            V(-28., UNDER, -20.),
            V(0., UNDER, -40.),
            V(0., 0.3, -40.),
            V(0., 25., -38.),
        ] {
            assert!(n.path(street, goal).is_some(), "no way to {goal:?}");
        }
        // The cooling stacks are islands. Only traversal powers reach them.
        assert!(!n.connected(START, V(10., 12., 0.)));
    }
}
