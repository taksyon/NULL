//! Which glass stands where. Glass looks and breaks in three very different ways, and both
//! the picture (panes.rs) and the splinters have to agree on which one it is.
//!
//! * [`Make::Toughened`]: the tower. Clean, thick, a little green at the edge. When it goes,
//!   the whole pane turns white with cracks at once and comes down as a curtain of crumbs.
//! * [`Make::Plain`]: shops and the houses of the old quarter. Thin and never quite flat. It
//!   breaks into long blades that run out from the point of impact, and some of them stay
//!   in the frame.
//! * [`Make::Wired`]: the pump works, the station and skylights over people's heads. A mesh
//!   of wire holds the pieces together, so it cracks like a spider's web and comes out in
//!   a few heavy flaps.
//!
//! Panes that touch each other in one opening are a [`Window`]. It knows whose house it is
//! in, and from that follow its frame (frames.rs), what is printed on it, what sticks to it
//! and how it mirrors (panes.rs).
//!
//! Nothing here is part of a saved game: the answer follows from the place alone.
use super::*;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Make {
    Toughened,
    Plain,
    Wired,
}

/// A pane as a flat sheet: its middle, the way it faces, and the two directions along it with
/// half the length of each. `v` points up, except in glass that lies flat.
#[derive(Clone, Copy, Debug)]
pub struct Sheet {
    pub p: V,
    pub n: V,
    pub u: V,
    pub v: V,
    pub w: f32,
    pub h: f32,
    pub make: Make,
}

/// The glass of a solid of the kind [`Kind::Glass`].
pub fn make(b: &Block) -> Make {
    let V(x, y, z) = b.p;
    // Over people's heads: skylights. The floor of the penthouse lies flat as well, but it is
    // something else entirely.
    if b.h.1 < 0.1 && !(24. ..26.).contains(&y) {
        return Make::Wired;
    }
    if in_tower(b.p) {
        return Make::Toughened;
    }
    // Below the street, and all of the works except for the canteen.
    let works = x < -6.5 && z < 16. && z > -16. && x > -21.;
    if y < 0. || works {
        return Make::Wired;
    }
    Make::Plain
}
fn in_tower(V(x, y, z): V) -> bool {
    x.abs() < 18.5 && (-70.5..-33.5).contains(&z) && y > 0.
}

/// The solid as a sheet.
pub fn sheet(b: &Block) -> Sheet {
    let (n, u, v) = if b.h.1 < 0.1 {
        (Y, X, Z)
    } else if b.h.0 < 0.1 {
        (X, Z, Y)
    } else {
        (Z, X, Y)
    };
    Sheet { p: b.p, n, u, v, w: b.h.dot(u), h: b.h.dot(v), make: make(b) }
}

/// The house a window belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum House {
    /// The outer walls of the tower: dark metal, thick glass that keeps out the heat.
    Tower,
    /// Glass walls between the rooms of the tower, each storey in its own way.
    Office,
    Lab,
    Archive,
    Board,
    /// Around the penthouse, from the floor to the ceiling, and its floor above the garden.
    Crown,
    Deck,
    /// Skylights.
    Roof,
    Works,
    Shop,
    Flat,
    Station,
    /// The low wings of the gates in the lobby. They stand free, without a wall around them.
    Gate,
}

/// All panes of one opening in a wall. They stand side by side in one plane.
#[derive(Clone, Debug)]
pub struct Window {
    /// Which solids of the level they are, from left to right along `sheet.u`.
    pub panes: Vec<usize>,
    /// The whole opening.
    pub sheet: Sheet,
    pub house: House,
    /// How far the wall reaches behind the glass and in front of it. `sheet.n` is in front.
    pub deep: (f32, f32),
    /// The floor below, from which hands and eyes are counted.
    pub floor: f32,
    /// How much rain gets to the side behind and to the one in front, from 0 to 1.
    pub rain: (f32, f32),
}

impl Window {
    /// Is any of its panes still there?
    pub fn whole(&self, g: &Game) -> bool {
        self.panes.iter().any(|i| g.pane(*i).is_some())
    }
    /// How far the face that one sees lies in front of the middle of the sheet. That only
    /// matters for glass as thick as a floor.
    pub fn skin(&self) -> f32 {
        if self.house == House::Deck { 0.0585 } else { 0. }
    }
}
/// Panes that were not there when the level was built: something put them up later. Each
/// counts as a window of its own.
pub fn loose(g: &Game) -> Vec<Window> {
    let new = |(i, b): &(usize, &Block)| b.kind == Kind::Glass && level().w.get(*i).is_none_or(|old| old.kind != Kind::Glass);
    g.w.iter().enumerate().filter(new).map(|(i, b)| window(level(), &[(i, sheet(b))])).collect()
}

fn house(s: &Sheet) -> House {
    let V(x, y, z) = s.p;
    if s.n == Y {
        return if s.make == Make::Wired { House::Roof } else { House::Deck };
    }
    if in_tower(s.p) {
        if s.w < 0.4 {
            return House::Gate;
        }
        return match level::FLOOR.iter().rposition(|f| y > *f) {
            Some(5) => House::Crown,
            _ if x.abs() > 17.5 || z > -34.5 || z < -69.5 => House::Tower,
            Some(2) => House::Lab,
            Some(3) => House::Archive,
            Some(4) => House::Board,
            _ => House::Office,
        };
    }
    match s.make {
        _ if y < 0. => House::Station,
        Make::Wired => House::Works,
        // The cook lives above his shop.
        _ if level::homes::inside(s.p) || y > 4. => House::Flat,
        _ => House::Shop,
    }
}

/// Do two sheets lie side by side in one plane, edge to edge?
fn touch(a: &Sheet, b: &Sheet) -> bool {
    let d = b.p - a.p;
    let (x, y) = (d.dot(a.u).abs() - a.w - b.w, d.dot(a.v).abs() - a.h - b.h);
    let near = |v: f32| v.abs() < 0.02;
    a.n == b.n && near(d.dot(a.n)) && (near(x) && near(d.dot(a.v)) && near(a.h - b.h) || near(y) && near(d.dot(a.u)) && near(a.w - b.w))
}

/// Every window of the level.
pub fn windows() -> &'static [Window] {
    static ALL: OnceLock<Vec<Window>> = OnceLock::new();
    ALL.get_or_init(|| find(level()))
}
fn find(l: &Level) -> Vec<Window> {
    let mut left: Vec<(usize, Sheet)> = l.w.iter().enumerate().filter(|(_, b)| b.kind == Kind::Glass).map(|(i, b)| (i, sheet(b))).collect();
    let mut all = Vec::new();
    while !left.is_empty() {
        let mut row = vec![left.remove(0)];
        let mut k = 0;
        while k < row.len() {
            let here = row[k].1;
            let (more, rest) = left.into_iter().partition(|(_, s)| touch(&here, s));
            row.extend::<Vec<_>>(more);
            left = rest;
            k += 1;
        }
        let along = |s: &Sheet| (s.p.dot(s.v), s.p.dot(s.u));
        row.sort_by(|a, b| along(&a.1).partial_cmp(&along(&b.1)).unwrap());
        all.push(window(l, &row));
    }
    all
}
fn window(l: &Level, row: &[(usize, Sheet)]) -> Window {
    let first = row[0].1;
    let ends = |axis: V, half: fn(&Sheet) -> f32| {
        row.iter().fold((1e9f32, -1e9f32), |(a, z), (_, s)| (a.min(s.p.dot(axis) - half(s)), z.max(s.p.dot(axis) + half(s))))
    };
    let (left, right) = ends(first.u, |s| s.w);
    let (low, high) = ends(first.v, |s| s.h);
    let mid = first.n * first.p.dot(first.n) + first.u * ((left + right) * 0.5) + first.v * ((low + high) * 0.5);
    let sheet = Sheet { p: mid, w: (right - left) * 0.5, h: (high - low) * 0.5, ..first };
    let Sheet { p, n, u, v, w, h, .. } = sheet;
    let solid = |b: &&Block| b.kind.floor() && !matches!(b.kind, Kind::Glass | Kind::City);
    // The wall around it, just past each edge. A shield in the middle of a room has none, but
    // it has a frame of its own.
    let mut deep = (0.3f32, 0.3f32);
    for frame in [false, true] {
        for q in [p + u * (w + 0.03), p - u * (w + 0.03), p + v * (h + 0.03), p - v * (h + 0.03)] {
            for b in l.built().iter().filter(|b| if frame { b.kind == Kind::Fitting } else { solid(b) }).filter(|b| b.holds(q)) {
                let to = (b.p - p).dot(n);
                let half = b.h.dot(n);
                // The wall of a room that ends at the glass is not the wall the glass sits in.
                if half - to.abs() > 0.02 {
                    deep = (deep.0.min(half - to), deep.1.min(half + to));
                }
            }
        }
        if deep != (0.3, 0.3) || n == Y {
            break;
        }
    }
    let below = |side: f32| {
        let q = p + n * (side * 0.6) - v * (h - 0.05);
        l.w.iter().filter(solid).filter(|b| (b.p.1 + b.h.1) < q.1 && Block { h: V(b.h.0, 900., b.h.2), ..**b }.holds(q)).map(|b| b.p.1 + b.h.1).fold(-99., f32::max)
    };
    let floor = if n == Y { p.1 } else { below(-1.).max(below(1.)) };
    let wet = |side: f32| {
        let q = p + n * (side * (0.4 + if side > 0. { deep.1 } else { deep.0 }));
        let open = l.zones.iter().find(|z| z.holds(q)).map_or(1., |z| z.open);
        // Below a balcony or an awning only what the wind carries arrives.
        let dry = l.w.iter().filter(solid).any(|b| b.ray(q, Y) < 14.);
        if open < 0.5 || n == Y && side < 0. { 0. } else if dry { 0.35 } else { 1. }
    };
    Window { panes: row.iter().map(|(i, _)| *i).collect(), sheet, house: house(&sheet), deep, floor, rain: (wet(-1.), wet(1.)) }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_window_has_a_wall_and_a_dry_side() {
        let all = windows();
        assert_eq!(all.iter().map(|w| w.panes.len()).sum::<usize>(), level().w.iter().filter(|b| b.kind == Kind::Glass).count());
        for w in all {
            let s = w.sheet;
            println!("{:?} {:?} at {:?} n {:?} {:.2} x {:.2}, {} panes, wall {:?}, floor {:.2}, rain {:?}", w.house, s.make, s.p, s.n, s.w * 2., s.h * 2., w.panes.len(), w.deep, w.floor, w.rain);
            assert!(w.deep.0 > 0.02 && w.deep.1 > 0.02 && (w.deep.0 < 0.29 || s.n == Y || w.house == House::Gate), "no wall around {w:?}");
            assert!(w.rain.0 == 0. || w.rain.1 == 0. || w.house == House::Works, "rain on both sides of {w:?}");
            assert!(s.n == Y || s.p.1 - s.h - w.floor > -0.01 && w.floor > -8., "no floor below {w:?}");
        }
    }

    #[test]
    fn a_pane_that_was_put_up_later_is_a_window_of_its_own() {
        let mut g = Game::new();
        assert!(loose(&g).is_empty(), "nothing has been put up yet");
        let old = windows()[0].panes[0];
        let pane = g.w[old];
        g.w.push(Block { p: pane.p + Y * 40., ..pane });
        // One that breaks is still no new one.
        g.w[old] = Block::GONE;
        let new = loose(&g);
        assert_eq!(new.len(), 1);
        assert_eq!(new[0].panes, [g.w.len() - 1]);
        assert!(new[0].whole(&g) && (windows()[0].panes.len() > 1 || !windows()[0].whole(&g)));
    }

    #[test]
    fn every_pane_knows_its_glass() {
        let l = level();
        let count = |m| l.w.iter().filter(|b| b.kind == Kind::Glass && make(b) == m).count();
        // The tower has most of them. The other two kinds are what one meets on the way there.
        assert!(count(Make::Toughened) > 120 && count(Make::Plain) > 15 && count(Make::Wired) > 15,
            "{} {} {}", count(Make::Toughened), count(Make::Plain), count(Make::Wired));
        for b in l.w.iter().filter(|b| b.kind == Kind::Glass) {
            let s = sheet(b);
            assert!(s.w > 0.2 && s.h > 0.2 && b.h.dot(s.n) < 0.1, "{b:?} is no pane: {s:?}");
        }
    }
}
