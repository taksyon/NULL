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
use std::collections::BinaryHeap;

/// Side length of the map squares used to look up nearby solids quickly.
const CELL: f32 = 3.;
/// Half width kept clear around a path. Slightly wider than a body, so that
/// followers do not catch on corners.
const GIRTH: f32 = 0.36;
/// Largest height change that can be walked without jumping.
const RISE: f32 = 0.45;

#[derive(Default)]
pub struct Nav {
    /// Standing positions.
    pub nodes: Vec<V>,
    /// Walkable neighbours of each node.
    links: Vec<Vec<u32>>,
    /// Nodes with the same number can reach each other.
    island: Vec<u32>,
    /// Nodes per grid column, for quick lookups by position.
    columns: HashMap<(i32, i32), Vec<u32>>,
    /// Static solids by map square.
    solids: HashMap<(i32, i32), Vec<Block>>,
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
                }
            }
        }
        for x in min.0.ceil() as i32..=max.0.floor() as i32 {
            for z in min.2.ceil() as i32..=max.2.floor() as i32 {
                for y in nav.floors(x as f32, z as f32) {
                    let p = V(x as f32, y, z as f32);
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
                    let key = (p.0 as i32 + dx, p.2 as i32 + dz);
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

    /// Height of the floor under the point `p`, if there is one within reach of a
    /// foot: a stair up or a stair and a half down. For drawing only, and called a
    /// lot, so it skips the finer points of [`Nav::floors`].
    pub fn ground(&self, p: V) -> Option<f32> {
        self.around(p.0, p.2)
            .iter()
            .filter(|b| (p.0 - b.p.0).abs() < b.h.0 && (p.2 - b.p.2).abs() < b.h.2 && b.kind.floor())
            .map(|b| b.top())
            .filter(|y| (p.1 - 0.4..p.1 + 0.32).contains(y))
            .max_by(f32::total_cmp)
    }

    /// Room for a standing person? The lowest half metre is ignored because on
    /// stairs it always intersects the next tread.
    fn free(&self, p: V) -> bool {
        let body = Block {
            p: p + Y * 1.12,
            h: V(GIRTH, 0.62, GIRTH),
            kind: Kind::Body,
        };
        !self.around(p.0, p.2).iter().any(|b| b.overlaps(body))
    }

    /// Can someone walk in a straight line from `a` and end up at `b`?
    pub fn walkable(&self, a: V, b: V) -> bool {
        let flat = (b - a).flat();
        let n = (flat.len() / 0.2).ceil().max(1.) as i32;
        let mut y = a.1;
        for i in 1..=n {
            let q = a + flat * (i as f32 / n as f32);
            // Follow the ground: the highest surface within one step of the feet.
            let Some(next) = self
                .floors(q.0, q.2)
                .into_iter()
                .filter(|f| (*f - y).abs() <= RISE)
                .max_by(f32::total_cmp)
            else {
                return false;
            };
            y = next;
            if !self.free(V(q.0, y, q.2)) {
                return false;
            }
        }
        (y - b.1).abs() < 0.3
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
        // Whoever stands too close already may still walk away.
        let bad = |q: V| shun.iter().any(|(p, r)| (q - *p).flat().len() < *r && (q.1 - p.1).abs() < 1.2 && (from - *p).flat().len() >= *r);
        let (start, goal) = (self.nearest(from)?, self.nearest(to)?);
        if self.island[start] != self.island[goal] {
            return None;
        }
        // A*: always continue from the node with the lowest cost so far plus
        // straight-line distance still to go. Costs are in whole centimetres,
        // because the heap needs numbers with a total order.
        let guess = |i: usize| ((self.nodes[i] - self.nodes[goal]).len() * 100.) as u32;
        let mut cost: HashMap<u32, (u32, u32)> = HashMap::new();
        let mut open = BinaryHeap::new();
        cost.insert(start as u32, (0, start as u32));
        open.push(Reverse((guess(start), start as u32)));
        while let Some(Reverse((estimate, i))) = open.pop() {
            if i as usize == goal {
                break;
            }
            let so_far = cost[&i].0;
            // A cheaper way here was found after this entry was queued.
            if estimate > so_far + guess(i as usize) {
                continue;
            }
            for &j in &self.links[i as usize] {
                if !shun.is_empty() && bad(self.nodes[j as usize]) {
                    continue;
                }
                let hop = (self.nodes[i as usize] - self.nodes[j as usize]).len() * 100.;
                let next = so_far + hop as u32;
                if cost.get(&j).is_none_or(|c| next < c.0) {
                    cost.insert(j, (next, i));
                    open.push(Reverse((next + guess(j as usize), j)));
                }
            }
        }
        // Walk back from the goal, then reverse.
        let mut route = vec![goal];
        while *route.last()? != start {
            route.push(cost.get(&(*route.last()? as u32))?.1 as usize);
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
                    j == i || straight() && self.walkable(at, points[j])
                })
                .unwrap_or(i);
            at = points[far];
            out.push(at);
            i = far + 1;
        }
        out
    }

    /// Reachable nodes between `near` and `far` metres from `p`, for searches.
    pub fn ring(&self, p: V, near: f32, far: f32) -> Vec<V> {
        let Some(home) = self.nearest(p) else {
            return Vec::new();
        };
        let r = far.ceil() as i32;
        let (x, z) = (p.0 as i32, p.2 as i32);
        let mut out = Vec::new();
        for i in (-r..=r).step_by(2) {
            for j in (-r..=r).step_by(2) {
                for &n in self.columns.get(&(x + i, z + j)).into_iter().flatten() {
                    let q = self.nodes[n as usize];
                    let d = (q - p).len();
                    if d >= near && d <= far && self.island[n as usize] == self.island[home] {
                        out.push(q);
                    }
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
    #[test]
    #[ignore = "prints where a route breaks, for level editing"]
    fn explain() {
        // Prints which region each grid point of one storey belongs to.
        let n = &level().nav;
        let y: f32 = std::env::var("STOREY").map_or(10., |v| v.parse().unwrap());
        let mut names: Vec<u32> = Vec::new();
        for z in -71..-33 {
            for x in -19..20 {
                let node = n.columns.get(&(x, z)).into_iter().flatten().find(|&&k| (n.nodes[k as usize].1 - y).abs() < 1.);
                let c = node.map_or('.', |&k| {
                    let id = n.island[k as usize];
                    let at = names.iter().position(|&m| m == id).unwrap_or_else(|| {
                        names.push(id);
                        names.len() - 1
                    });
                    char::from_digit(at as u32 % 36, 36).unwrap()
                });
                print!("{c}");
            }
            println!(" {z}");
        }
    }
    #[test]
    #[ignore = "prints one step of a walk in detail"]
    fn step_by_step() {
        let n = &level().nav;
        for (a, b) in [(V(-15., 10., -61.), V(-15., 10., -62.)), (V(-15., 10., -62.), V(-15., 10., -63.)), (V(-12., 15., -56.), V(-11., 15., -56.)), (V(-12., 15., -56.), V(-13., 15., -56.)), (V(-8., 15., -46.), V(-8., 15., -45.))] {
            println!("{a:?} -> {b:?}: {} / back {}", n.walkable(a, b), n.walkable(b, a));
            for k in 0..=5 {
                let q = a + (b - a) * (k as f32 / 5.);
                println!("  {q:?} floors {:?} free {}", n.floors(q.0, q.2), n.free(q));
            }
        }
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
