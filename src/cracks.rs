//! Where the cracks run when a pane breaks: how each of the three kinds of glass comes apart,
//! as flat outlines on the sheet. shards.rs lets the pieces fall.
//!
//! * Toughened glass is under tension everywhere. One crack is enough, and all of it turns
//!   into crumbs at once. For a moment the crumbs hang together in [`clumps`].
//! * In plain glass cracks run away from the blow like the rays of a [`star`], with a few
//!   rings across. What lies between two rays is a long blade.
//! * Wired glass cracks like a spider's web, but the mesh in it holds on. It is [`torn`]
//!   open from the middle, and what is left hangs from the frame in flaps.
//!
//! Everything here is a flat, convex outline, because those are easy to cut in two. The same
//! numbers always give the same cracks.
use super::*;
use std::f32::consts::TAU;

/// A place on the sheet: metres to the side and up from its middle.
pub type Spot = (f32, f32);

/// Random numbers that come out the same for the same blow.
pub struct Dice(u32);
impl Dice {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b1))
    }
    /// 0..1
    pub fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(1);
        chance(self.0)
    }
    /// The beginning of other dice.
    pub fn bits(&mut self) -> u32 {
        (self.roll() as f64 * 4.2e9) as u32
    }
    pub fn span(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.roll()
    }
    /// -1..1, and rarely close to the ends.
    pub fn sway(&mut self) -> f32 {
        self.roll() + self.roll() - 1.
    }
    /// Does something happen that happens in this share of all cases?
    pub fn bet(&mut self, share: f32) -> bool {
        self.roll() < share
    }
    pub fn sign(&mut self) -> f32 {
        if self.bet(0.5) { 1. } else { -1. }
    }
}

/// What is left of an outline when everything to the right of the line through `p` along
/// `d` is cut away.
pub fn keep(shape: &[Spot], p: Spot, d: Spot) -> Vec<Spot> {
    let side = |q: Spot| d.0 * (q.1 - p.1) - d.1 * (q.0 - p.0);
    let mut out = Vec::with_capacity(shape.len() + 1);
    for (i, &a) in shape.iter().enumerate() {
        let b = shape[(i + 1) % shape.len()];
        let (sa, sb) = (side(a), side(b));
        if sa >= 0. {
            out.push(a);
        }
        if sa * sb < 0. {
            let t = sa / (sa - sb);
            out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        }
    }
    // Specks and lines are nothing.
    if out.len() < 3 || area(&out) < 1e-6 {
        out.clear();
    }
    out
}
/// Both halves.
pub fn split(shape: &[Spot], p: Spot, d: Spot) -> [Vec<Spot>; 2] {
    [keep(shape, p, d), keep(shape, p, (-d.0, -d.1))]
}
pub fn area(shape: &[Spot]) -> f32 {
    let mut sum = 0.;
    for (i, a) in shape.iter().enumerate() {
        let b = shape[(i + 1) % shape.len()];
        sum += a.0 * b.1 - b.0 * a.1;
    }
    sum.abs() * 0.5
}
/// The middle of its weight.
pub fn middle(shape: &[Spot]) -> Spot {
    let (mut x, mut y, mut sum) = (0., 0., 0.);
    let o = shape[0];
    for i in 1..shape.len() - 1 {
        let (a, b) = (shape[i], shape[i + 1]);
        let weight = (a.0 - o.0) * (b.1 - o.1) - (b.0 - o.0) * (a.1 - o.1);
        x += (o.0 + a.0 + b.0) / 3. * weight;
        y += (o.1 + a.1 + b.1) / 3. * weight;
        sum += weight;
    }
    if sum.abs() < 1e-9 { o } else { (x / sum, y / sum) }
}
/// How far the farthest corner is from `p`.
pub fn reach(shape: &[Spot], p: Spot) -> f32 {
    shape.iter().map(|q| (q.0 - p.0).hypot(q.1 - p.1)).fold(0., f32::max)
}
/// The whole pane, `w` and `h` being half its size.
pub fn sheet(w: f32, h: f32) -> Vec<Spot> {
    vec![(-w, -h), (w, -h), (w, h), (-w, h)]
}
/// A random place inside an outline.
pub fn inside(shape: &[Spot], dice: &mut Dice) -> Spot {
    let c = middle(shape);
    let i = (dice.roll() * shape.len() as f32) as usize % shape.len();
    let (a, b) = (shape[i], shape[(i + 1) % shape.len()]);
    let (s, t) = (dice.roll().sqrt(), dice.roll());
    let e = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    (c.0 + (e.0 - c.0) * s, c.1 + (e.1 - c.1) * s)
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// Toughened glass, hit at `at`: clumps of crumbs that hold together for another moment.
/// Around the blow they are as small as a finger's width, far from it larger than a hand
/// and very different in size. `size` is the usual distance between two of them.
pub fn clumps(w: f32, h: f32, at: Spot, size: f32, dice: &mut Dice) -> Vec<Vec<Spot>> {
    // A grid of points, shaken, and drawn together around the blow. Each point gets all
    // that is closer to it than to any other.
    let far = (w + at.0.abs()).hypot(h + at.1.abs()) + 2. * size;
    let n = (far / size).ceil() as i32;
    let wide = (2 * n + 1) as usize;
    let mut points: Vec<Option<Spot>> = vec![None; wide * wide];
    for j in -n..=n {
        for i in -n..=n {
            let x = (i as f32 + 0.5 * (j & 1) as f32 + 0.42 * dice.sway()) * size;
            let y = (j as f32 * 0.88 + 0.42 * dice.sway()) * size;
            let r = x.hypot(y);
            // Without some of them their neighbours become larger.
            let lost = dice.bet(0.30) && r > 0.45;
            let tight = 0.34 + 0.66 * smooth(r / 0.95);
            let q = (at.0 + x * tight, at.1 + y * tight);
            if !lost && q.0.abs() < w + 1.5 * size && q.1.abs() < h + 1.5 * size {
                points[(j + n) as usize * wide + (i + n) as usize] = Some(q);
            }
        }
    }
    let mut out = Vec::new();
    let whole = sheet(w, h);
    for j in 0..wide as i32 {
        for i in 0..wide as i32 {
            let Some(p) = points[j as usize * wide + i as usize] else { continue };
            let mut shape = whole.clone();
            for (dj, di) in RINGS {
                let (a, b) = (j + dj, i + di);
                if a < 0 || b < 0 || a >= wide as i32 || b >= wide as i32 {
                    continue;
                }
                let Some(q) = points[a as usize * wide + b as usize] else { continue };
                let d = (q.0 - p.0, q.1 - p.1);
                // Too far away to take anything from this one.
                if d.0.hypot(d.1) > 2. * reach(&shape, p) {
                    continue;
                }
                shape = keep(&shape, ((p.0 + q.0) * 0.5, (p.1 + q.1) * 0.5), (-d.1, d.0));
                if shape.is_empty() {
                    break;
                }
            }
            if !shape.is_empty() {
                out.push(shape);
            }
        }
    }
    out
}
/// The neighbours in a grid, nearest first.
const RINGS: [(i32, i32); 48] = {
    let mut out = [(0, 0); 48];
    let (mut n, mut ring) = (0, 1);
    while ring <= 3 {
        let mut j = -ring;
        while j <= ring {
            let mut i = -ring;
            while i <= ring {
                if j == -ring || j == ring || i == -ring || i == ring {
                    out[n] = (j, i);
                    n += 1;
                }
                i += 1;
            }
            j += 1;
        }
        ring += 1;
    }
    out
};

/// A piece of plain glass.
#[derive(Clone, Debug)]
pub struct Blade {
    pub shape: Vec<Spot>,
    /// It is held by the frame.
    pub held: bool,
    /// It stays there for good.
    pub stays: bool,
}

/// Which sides of a pane are held by something: right, left, above, below.
pub type Held = [bool; 4];

/// Plain glass, hit at `at`.
pub fn star(w: f32, h: f32, at: Spot, held: Held, dice: &mut Dice) -> Vec<Blade> {
    let whole = sheet(w, h);
    let count = 10 + (dice.roll() * 6.) as usize;
    let first = dice.roll() * TAU;
    // No two rays are the same distance apart.
    let rays: Vec<f32> = (0..count).map(|i| first + (i as f32 + 0.62 * dice.sway()) / count as f32 * TAU).collect();
    let mut out = Vec::new();
    for (i, &a) in rays.iter().enumerate() {
        let b = if i + 1 < count { rays[i + 1] } else { rays[0] + TAU };
        let sector = keep(&keep(&whole, at, (a.cos(), a.sin())), at, (-b.cos(), -b.sin()));
        if sector.is_empty() {
            continue;
        }
        let mid = (a + b) * 0.5;
        let far = reach(&sector, at);
        let mut rest = sector;
        // Rings are never complete. Each sector decides for itself where they cross it.
        for (from, to, share) in [(0.05, 0.13, 0.92), (0.19, 0.42, 0.78), (0.55, 0.95, 0.5)] {
            let r = dice.span(from, to);
            if !dice.bet(share) || r + 0.14 > far {
                continue;
            }
            let lean = mid + TAU / 4. + 0.42 * dice.sway();
            let p = (at.0 + mid.cos() * r, at.1 + mid.sin() * r);
            // Left of the line is what looks back at the blow.
            let [near, beyond] = split(&rest, p, (lean.cos(), lean.sin()));
            if near.is_empty() || beyond.is_empty() {
                continue;
            }
            out.push(Blade { shape: near, held: false, stays: false });
            rest = beyond;
        }
        // Where two rays are far apart, a new one begins on the way.
        let mut wide = vec![rest];
        for _ in 0..3 {
            let mut next = Vec::new();
            for shape in wide {
                let c = middle(&shape);
                let turn = (c.1 - at.1).atan2(c.0 - at.0);
                let across = shape.iter().map(|q| (q.1 - c.1) * turn.cos() - (q.0 - c.0) * turn.sin());
                let (low, high) = across.fold((0f32, 0f32), |(l, h), x| (l.min(x), h.max(x)));
                let much = high - low;
                if much > 0.34 || much > 0.16 && dice.bet(0.24) {
                    let lean = turn + 0.35 * dice.sway();
                    let from = (c.0 - turn.sin() * 0.2 * much * dice.sway(), c.1 + turn.cos() * 0.2 * much * dice.sway());
                    next.extend(split(&shape, from, (lean.cos(), lean.sin())).into_iter().filter(|s| !s.is_empty()));
                } else {
                    next.push(shape);
                }
            }
            wide = next;
        }
        for shape in wide {
            teeth(shape, w, h, held, dice, &mut out);
        }
    }
    out
}

/// A piece that reaches the frame. Often it breaks off some way in front of it, and a
/// pointed tooth stays behind: most of all below, where it stands, and in the corners.
fn teeth(shape: Vec<Spot>, w: f32, h: f32, held: Held, dice: &mut Dice, out: &mut Vec<Blade>) {
    // The outward direction of each side, how often something stays there, and how long.
    let sides = [((0., -1.), h, 0.80, 0.21), ((-1., 0.), w, 0.55, 0.17), ((1., 0.), w, 0.55, 0.17), ((0., 1.), h, 0.42, 0.13)];
    let on = |q: Spot, (n, far, ..): &(Spot, f32, f32, f32)| q.0 * n.0 + q.1 * n.1 > far - 0.002;
    let there = |s: &&(Spot, f32, f32, f32)| holds(held, s.0) && shape.iter().filter(|q| on(**q, s)).count() > 1;
    let touched: Vec<_> = sides.iter().filter(there).collect();
    let held = !touched.is_empty();
    let mut rest = shape;
    let corner = touched.len() > 1;
    for s in touched {
        let (n, far, share, long) = *s;
        if !dice.bet(if corner { 0.92 } else { share }) || rest.is_empty() {
            continue;
        }
        // Its foot on the frame, from one end to the other.
        let along = |q: &Spot| q.1 * n.0 - q.0 * n.1;
        let foot = rest.iter().filter(|q| on(**q, s)).map(along).fold((9e9f32, -9e9f32), |(a, b), x| (a.min(x), b.max(x)));
        let wide = foot.1 - foot.0;
        if wide < 0.02 {
            continue;
        }
        let up = (dice.span(0.25, 1.) * long * if corner { 1.35 } else { 1. }).min(wide * 2.6 + 0.02);
        // The break rises from one end of the foot to the crack at the other end.
        let low = dice.span(0., 0.012);
        let [a, b] = if dice.bet(0.5) { [low, up] } else { [up, low] };
        let place = |x: f32, deep: f32| (n.0 * (far - deep) - n.1 * x, n.1 * (far - deep) + n.0 * x);
        let (p, q) = (place(foot.0, a), place(foot.1, b));
        let d = (q.0 - p.0, q.1 - p.1);
        let [one, two] = split(&rest, p, d);
        // The tooth is the half with the foot in it. Sometimes that is no more than a speck.
        let mid = place((foot.0 + foot.1) * 0.5, 0.);
        let left = d.0 * (mid.1 - p.1) - d.1 * (mid.0 - p.0) >= 0.;
        let (tooth, others) = if left { (one, two) } else { (two, one) };
        if tooth.is_empty() {
            continue;
        }
        out.push(Blade { shape: tooth, held: true, stays: true });
        rest = others;
    }
    if !rest.is_empty() {
        out.push(Blade { shape: rest, held, stays: false });
    }
}

/// Is the side of the pane that faces this way held?
fn holds(held: Held, n: Spot) -> bool {
    held[if n.0 > 0. { 0 } else if n.0 < 0. { 1 } else if n.1 > 0. { 2 } else { 3 }]
}

/// A piece of torn mesh that still hangs in the frame.
#[derive(Clone, Debug)]
pub struct Flap {
    pub shape: Vec<Spot>,
    /// Out of the pane, towards the side of the frame that holds it, and how far that is
    /// from the middle of the pane.
    pub side: Spot,
    pub far: f32,
    /// The one that is heavy enough to swing.
    pub heavy: bool,
}

/// Wired glass, hit at `at`: what stays in the frame, and what is torn out of the middle.
/// `up` tells whether there is an above and below: skylights lie flat.
pub fn torn(w: f32, h: f32, at: Spot, up: bool, held: Held, dice: &mut Dice) -> (Vec<Flap>, Vec<Vec<Spot>>) {
    let mut flaps = Vec::new();
    let mut hole = sheet(w, h);
    // Strips along the four sides. Those at the sides and below are short, or nobody could
    // climb through.
    let sides = [((0., 1.), h, w), ((0., -1.), h, w), ((1., 0.), w, h), ((-1., 0.), w, h)];
    for (k, (n, far, half)) in sides.into_iter().enumerate() {
        let across = if n.0 == 0. { 2. * h } else { 2. * w };
        let most = if k == 1 && up { 0.13 } else { 0.17 };
        let deep = across * dice.span(0.07, most);
        let lean = 0.10 * dice.sway();
        let p = (n.0 * (far - deep), n.1 * (far - deep));
        // Left of this line is the strip. It runs with the side of the frame to its right.
        let d = (n.1 - n.0 * lean, -n.0 - n.1 * lean);
        let [strip, rest] = split(&hole, p, d);
        if strip.is_empty() || rest.is_empty() || !holds(held, n) {
            continue;
        }
        hole = rest;
        // It tears across as well, and every part bends in its own way.
        let parts = if half > 0.6 { 3 } else { 2 };
        let mut left = strip;
        for i in 1..parts {
            let x = half * (2. * i as f32 / parts as f32 - 1. + 0.3 * dice.sway());
            let a = 0.5 * dice.sway();
            // Along the strip is to the right of the outward direction.
            let q = (n.1 * x, -n.0 * x);
            let (dx, dy) = (n.0 + n.1 * a, n.1 - n.0 * a);
            let [one, two] = split(&left, q, (dx, dy));
            if one.is_empty() || two.is_empty() {
                continue;
            }
            flaps.push(Flap { shape: one, side: n, far, heavy: false });
            left = two;
        }
        flaps.push(Flap { shape: left, side: n, far, heavy: false });
    }
    // The heavy one: from the top, beside the blow, wherever there is more room.
    let aside = if at.0 > 0. { -1. } else { 1. };
    // Never more than a good half of the width, or nothing would be left to fall out.
    let x = (at.0 + aside * dice.span(0.02, 0.12) * w).clamp(-0.3 * w, 0.3 * w);
    let [one, two] = split(&hole, (x, 0.), (0.12 * dice.sway(), 1.));
    let (mine, other) = if aside < 0. { (one, two) } else { (two, one) };
    let mut out = Vec::new();
    if !mine.is_empty() {
        let y = h * dice.span(-0.12, 0.22);
        let [below, above] = split(&mine, (x, y), (-1., 0.22 * dice.sway()));
        if held[2] && !above.is_empty() {
            flaps.push(Flap { shape: above, side: (0., 1.), far: h, heavy: true });
        } else {
            out.push(above);
        }
        out.push(below);
    }
    // The rest comes out in two or three pieces.
    if !other.is_empty() {
        out.extend(split(&other, at, (1., 0.8 * dice.sway())));
    }
    out.retain(|s| !s.is_empty());
    (flaps, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn total(shapes: impl Iterator<Item = Vec<Spot>>) -> f32 {
        shapes.map(|s| area(&s)).sum()
    }
    /// Places to hit a pane, some of them awkward.
    const BLOWS: [Spot; 6] = [(0., 0.), (0.3, -0.4), (-0.99, 0.8), (1., 1.), (0.02, -0.95), (-1., -1.)];

    #[test]
    fn no_glass_gets_lost_when_a_pane_comes_apart() {
        for (i, at) in BLOWS.into_iter().enumerate() {
            let mut dice = Dice::new(i as u32 + 7);
            let whole = 4.;
            let clumps = total(clumps(1., 1., at, 0.15, &mut dice).into_iter());
            assert!((clumps - whole).abs() < 0.06, "clumps {clumps} at {at:?}");
            for held in [[true; 4], [true, false, true, true], [false, false, true, true], [false, true, false, true]] {
                let star = total(star(1., 1., at, held, &mut dice).into_iter().map(|b| b.shape));
                assert!((star - whole).abs() < 0.02, "star {star} at {at:?}");
                let (flaps, out) = torn(1., 1., at, true, held, &mut dice);
                let torn = total(flaps.into_iter().map(|f| f.shape)) + total(out.into_iter());
                assert!((torn - whole).abs() < 0.02, "torn {torn} at {at:?}");
            }
        }
    }
    #[test]
    fn cracks_begin_where_the_pane_was_hit() {
        let at = (0.4, -0.3);
        let mut dice = Dice::new(3);
        // Toughened: the clumps next to the blow are the small ones.
        let all = clumps(1.2, 1.5, at, 0.16, &mut dice);
        let mean = |near: bool| {
            let some: Vec<f32> = all.iter().filter(|s| { let c = middle(s); ((c.0 - at.0).hypot(c.1 - at.1) < 0.3) == near }).map(|s| area(s)).collect();
            some.iter().sum::<f32>() / some.len() as f32
        };
        assert!(mean(true) < mean(false) * 0.5, "{} {}", mean(true), mean(false));
        // Plain: many pieces have a corner exactly there.
        let star = star(1.2, 1.5, at, [true; 4], &mut dice);
        let there = star.iter().filter(|b| b.shape.iter().any(|q| (q.0 - at.0).hypot(q.1 - at.1) < 1e-3)).count();
        assert!(there >= 8, "{there}");
        // Long blades, not crumbs.
        assert!(star.iter().any(|b| !b.stays && reach(&b.shape, middle(&b.shape)) > 0.35));
        assert!(star.iter().any(|b| b.stays));
    }
    #[test]
    fn the_torn_mesh_leaves_a_way_through() {
        for (i, at) in BLOWS.into_iter().enumerate() {
            let (flaps, out) = torn(1., 0.9, at, true, [true; 4], &mut Dice::new(i as u32 * 31));
            assert!(flaps.iter().any(|f| f.heavy), "{at:?}");
            let light: f32 = flaps.iter().filter(|f| !f.heavy).map(|f| area(&f.shape)).sum();
            assert!(light < 0.6 * 3.6, "{light} at {at:?}");
            assert!(out.iter().map(|s| area(s)).sum::<f32>() > 0.25 * 3.6, "{at:?}");
        }
    }
    #[test]
    fn nothing_hangs_from_a_side_without_a_frame() {
        for (i, at) in BLOWS.into_iter().enumerate() {
            let mut dice = Dice::new(i as u32 * 17 + 3);
            // Only the right side and the floor hold this one.
            let held = [true, false, false, true];
            for blade in star(1., 1., at, held, &mut dice).iter().filter(|b| b.stays) {
                assert!(blade.shape.iter().any(|q| q.0 > 0.99 || q.1 < -0.99), "{blade:?}");
            }
            let (flaps, _) = torn(1., 1., at, true, held, &mut dice);
            assert!(!flaps.is_empty() && flaps.iter().all(|f| f.side == (1., 0.) || f.side == (0., -1.)), "{flaps:?}");
        }
    }
}
