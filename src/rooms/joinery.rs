//! Fine joinery: floors of single planks and slabs, panelled walls, books, bottles, lampshades.
//!
//! The rooms at the top of the tower were made by people who had time. What tells their work
//! from a game is that nothing runs on for ever: a floor is many boards, none of them quite
//! level and none quite the colour of the next. A wall is many leaves with a dark gap between
//! them, and a shelf is many books that nobody pushed back in line.
//!
//! carpenter.rs builds pieces that can be walked around. Everything in here is only ever seen
//! from the front, so it is drawn from the front only, and there can be a lot of it.
use super::*;
use bake::{Patch, Shape};
use carpenter::{metal, plain, Bench};
use fittings::{shelter, skin::*, takes_light, Paint, CHUNK};
use mesh::{cross, emit};

/// The dark between things: gaps, backs of shelves, the inside of a drain.
pub const DARK: Paint = plain(0x0b0a09, 1.);
/// Old brass that is polished where hands get to it.
pub const BRASS: Paint = metal(0x8c6b35, 0.62);
/// Black marble with a grey vein. The slabs are 1.5 metres wide (hall.frag).
pub const NERO: Paint = Paint(MARBLE, 0x1c1d20, 0.42);
/// Added to the kind of a surface that somebody wipes every day, a table top or a counter.
/// hall.frag then leaves out the grime of floors, and marble comes in one piece.
pub const WIPED: f32 = 0.0625;
/// Paper and fine cloth: nobody sees the grain of it. Above 1.3 hall.frag shows none, and no
/// grime of floors either. Walls stay below that, whatever `panel` does to their gloss.
pub const fn soft(tint: u32) -> Paint {
    plain(tint, 1.4)
}

/// Four numbers as in level.rs: from west to east, from north to south.
pub type Area = [f32; 4];

/// A colour, darker or lighter.
pub fn toned(tint: u32, k: f32) -> u32 {
    let part = |s: u32| ((((tint >> s) & 255) as f32 * k).round().clamp(0., 255.) as u32) << s;
    part(16) | part(8) | part(0)
}
/// Always the same dice for the same number.
pub fn dice(i: i32) -> f32 {
    chance(i as u32)
}
/// A number for a place, to throw the dice with.
pub fn seed(p: V) -> i32 {
    (p.0 * 37. + p.1 * 11. + p.2 * 73.).abs() as i32
}

// --- Small parts ---

/// Screws, wires, handles and strips for the carpenter's bench. A rounded board takes 108
/// triangles and a rod 80. That is right for the leg of a table and wasted on a screw. What is
/// thinner than a finger gets its shape from a dozen, and nobody draws it at all from where it
/// would be smaller than a pixel.
pub trait Small {
    /// A little block with sharp edges.
    fn slip(&mut self, mid: V, size: V, paint: Paint);
    /// A short cylinder or cone, closed at both ends.
    fn stud(&mut self, a: V, b: V, radii: (f32, f32), paint: Paint, sides: usize);
    /// A thin rod.
    fn wire(&mut self, a: V, b: V, r: f32, paint: Paint);
    /// A ring in the plane of two directions.
    fn eyelet(&mut self, mid: V, plane: (V, V), r: f32, thick: f32, paint: Paint);
    /// A cable that hangs down by `sag` in the middle.
    fn cord(&mut self, a: V, b: V, sag: f32, r: f32, paint: Paint);
    /// A tube along a line of points.
    fn tube(&mut self, line: &[V], r: f32, sides: usize, paint: Paint);
}

/// Draw something small, `thin` metres thick. The thinner, the closer one has to be to see it.
fn tiny(b: &mut Builder, (low, high): (V, V), thin: f32, paint: Paint, draw: impl FnOnce(&mut geometry::Batch)) {
    let before = (b.fine, b.tiny);
    b.fine |= thin < 0.05;
    b.tiny |= thin < 0.018;
    b.round((low + high) * 0.5, high - low, paint.0, |batch| {
        batch.color(paint.1, paint.2);
        draw(batch);
    });
    (b.fine, b.tiny) = before;
}

/// The box around some points, `r` larger on every side.
fn around(line: &[V], r: f32) -> (V, V) {
    let mut both = (line[0], line[0]);
    for p in line {
        both.0 = V(both.0.0.min(p.0), both.0.1.min(p.1), both.0.2.min(p.2));
        both.1 = V(both.1.0.max(p.0), both.1.1.max(p.1), both.1.2.max(p.2));
    }
    (both.0 - V(r, r, r), both.1 + V(r, r, r))
}

/// The skin of a tube along a line of points in the world, open at its ends. If the last point
/// is the first one again, it closes.
pub fn skin_of_tube(batch: &mut geometry::Batch, line: &[V], r: f32, sides: usize) {
    let n = line.len();
    let closed = (line[0] - line[n - 1]).len() < 1e-4;
    let way = |i: usize| {
        let before = if i > 0 { i - 1 } else if closed { n - 2 } else { 0 };
        let after = if i + 1 < n { i + 1 } else if closed { 1 } else { n - 1 };
        (line[after] - line[before]).unit()
    };
    let ring = |i: usize, u: V| -> Vec<(V, V)> {
        let v = cross(way(i), u);
        (0..=sides)
            .map(|k| {
                let a = std::f32::consts::TAU * k as f32 / sides as f32;
                let n = u * a.cos() + v * a.sin();
                (line[i] + n * r, n)
            })
            .collect()
    };
    let d = way(0);
    let mut u = cross(d, if d.1.abs() < 0.92 { Y } else { X }).unit();
    let mut last = ring(0, u);
    for i in 1..n {
        // Every ring is turned as little as possible against the one before.
        let d = way(i);
        u = (u - d * u.dot(d)).unit();
        let next = ring(i, u);
        for k in 0..sides {
            for (p, m) in [last[k], last[k + 1], next[k + 1], next[k]] {
                emit(batch, p, m);
            }
        }
        last = next;
    }
}

impl Small for Bench<'_> {
    fn slip(&mut self, mid: V, size: V, paint: Paint) {
        let mut long = [size.0, size.1, size.2];
        long.sort_by(f32::total_cmp);
        // A large sheet needs the light of the room on its face, spot by spot.
        if long[1] > 0.12 && long[1] * long[2] > 0.04 {
            return self.board(mid, size, 0.0012, paint);
        }
        let p = self.at(mid.0, mid.1, mid.2);
        let (u, v, w) = (self.way(size.0 * 0.5, 0., 0.), self.way(0., size.1 * 0.5, 0.), self.way(0., 0., size.2 * 0.5));
        let reach = u.abs() + v.abs() + w.abs();
        tiny(self.b, (p - reach, p + reach), long[1], paint, |batch| {
            for (a, c, n) in [(u, v, w), (v, w, u), (w, u, v)] {
                for t in [1., -1.] {
                    let m = n.unit() * t;
                    batch.normal(m.0, m.1, m.2);
                    batch.quad(p + n * t - a - c * t, a * 2., c * (2. * t));
                }
            }
        });
    }
    fn stud(&mut self, a: V, b: V, (r, end): (f32, f32), paint: Paint, sides: usize) {
        let (p, q) = (self.at(a.0, a.1, a.2), self.at(b.0, b.1, b.2));
        let d = (q - p).unit();
        let u = cross(d, if d.1.abs() < 0.92 { Y } else { X }).unit();
        let v = cross(d, u);
        let slope = (r - end) / (q - p).len().max(1e-5);
        tiny(self.b, around(&[p, q], r.max(end)), (r.max(end) * 2.).min((q - p).len() * 2.), paint, |batch| {
            let out = |k: usize| {
                let a = std::f32::consts::TAU * k as f32 / sides as f32;
                u * a.cos() + v * a.sin()
            };
            for k in 0..sides {
                let (x, y) = (out(k), out(k + 1));
                for (at, n) in [(p + x * r, x), (p + y * r, y), (q + y * end, y), (q + x * end, x)] {
                    emit(batch, at, (n + d * slope).unit());
                }
            }
            // The ends, two corners at a time.
            for (at, r, n) in [(p, r, d * -1.), (q, end, d)] {
                for k in 0..(sides - 1) / 2 {
                    let i = k * 2;
                    for j in [0, i + 1, i + 2, (i + 3).min(sides)] {
                        emit(batch, at + out(j) * r, n);
                    }
                }
            }
        });
    }
    fn wire(&mut self, a: V, b: V, r: f32, paint: Paint) {
        let sides = if r < 0.003 { 4 } else if r < 0.008 { 6 } else { 8 };
        self.stud(a, b, (r, r), paint, sides);
    }
    fn eyelet(&mut self, mid: V, (x, y): (V, V), r: f32, thick: f32, paint: Paint) {
        let n = if r < 0.03 { 10 } else if r < 0.12 { 18 } else { 32 };
        let line: Vec<V> = (0..=n)
            .map(|k| {
                let a = std::f32::consts::TAU * (k % n) as f32 / n as f32;
                mid + x * (a.cos() * r) + y * (a.sin() * r)
            })
            .collect();
        self.tube(&line, thick, if thick < 0.005 { 5 } else { 7 }, paint);
    }
    fn cord(&mut self, a: V, b: V, sag: f32, r: f32, paint: Paint) {
        let n = ((b - a).len() / 0.14 + sag * 6.).clamp(4., 20.) as i32;
        // Down is down, however the piece is turned.
        let down = V(self.way(1., 0., 0.).1, self.way(0., 1., 0.).1, self.way(0., 0., 1.).1);
        let line: Vec<V> = (0..=n)
            .map(|i| {
                let t = i as f32 / n as f32;
                a.mix(b, t) - down * (sag * 4. * t * (1. - t))
            })
            .collect();
        self.tube(&line, r, if r < 0.008 { 5 } else { 8 }, paint);
    }
    fn tube(&mut self, line: &[V], r: f32, sides: usize, paint: Paint) {
        let line: Vec<V> = line.iter().map(|p| self.at(p.0, p.1, p.2)).collect();
        tiny(self.b, around(&line, r), r * 2., paint, |batch| skin_of_tube(batch, &line, r, sides));
    }
}

/// One step along something forged: its middle there, half its width, half its thickness, and how
/// far its edges stand up (a spoon).
pub type Step = (V, f32, f32, f32);

/// Flat metal, or a strip of cloth, along a line of steps: cutlery, clasps, the pleats of a
/// napkin. Its width lies along the piece, from left to right.
pub fn forged(k: &mut Bench, line: &[Step], paint: Paint) {
    let (right, up) = (k.way(1., 0., 0.), k.way(0., 1., 0.));
    let widest = line.iter().fold(0f32, |w, s| w.max(s.1));
    let sides = if widest < 0.002 { 5 } else { 10 };
    let steps: Vec<Step> = line.iter().map(|&(p, w, t, cup)| (k.at(p.0, p.1, p.2), w, t, cup)).collect();
    let middles: Vec<V> = steps.iter().map(|s| s.0).collect();
    let turn = |j: usize| (std::f32::consts::TAU * j as f32 / sides as f32).sin_cos();
    let skin = |i: usize, j: usize| {
        let ((p, w, t, cup), (sin, cos)) = (steps[i], turn(j));
        p + right * (w * cos) + up * (t * sin + cup * cos * cos)
    };
    let face = |i: usize, j: usize| {
        let ((_, w, t, cup), (sin, cos)) = (steps[i], turn(j));
        let about = right * (-w.max(1e-4) * sin) + up * (t * cos - 2. * cup * cos * sin);
        let along = skin((i + 1).min(steps.len() - 1), j) - skin(i.max(1) - 1, j);
        let n = cross(about, along).unit();
        // Away from the middle, whichever way the line runs.
        if n.dot(right * (cos * t) + up * (sin * w)) < 0. { n * -1. } else { n }
    };
    tiny(k.b, around(&middles, widest), widest * 2., paint, |batch| {
        for i in 1..steps.len() {
            for j in 0..sides {
                for (i, j) in [(i - 1, j), (i - 1, j + 1), (i, j + 1), (i, j)] {
                    emit(batch, skin(i, j), face(i, j));
                }
            }
        }
    });
}

/// A cloth that somebody dropped: how wide, high and deep the heap is. `seed` makes the folds.
pub fn crumpled(k: &mut Bench, mid: V, size: V, seed: i32, paint: Paint) {
    const N: i32 = 18;
    let dice: Vec<f32> = (0..20).map(|i| k.dice(seed * 20 + i)).collect();
    let place = |i: i32, j: i32| {
        let (s, t) = (i as f32 / N as f32 * 2. - 1., j as f32 / N as f32 * 2. - 1.);
        // Folds that run across each other, round on top and sharp in between.
        let mut h = 0.;
        for f in 0..4 {
            let (sin, cos) = (dice[f] * std::f32::consts::TAU).sin_cos();
            let (x, y) = (s * cos + t * sin, t * cos - s * sin);
            h += (0.42 - 0.07 * f as f32) * ((2.4 + 1.3 * f as f32) * x + 5. * dice[f + 4] + 0.7 * (2.3 * y + 6. * dice[f + 8]).sin()).sin().abs();
        }
        // The hem lies on the table, and it is no longer a square.
        let far = s.abs().max(t.abs());
        let hem = 1. - far.powi(4);
        let (bend_s, bend_t) = (0.16 * (2.6 * t + 6. * dice[12]).sin(), 0.16 * (2.9 * s + 6. * dice[13]).sin());
        let round = 1. - 0.24 * (s * t).abs();
        k.at(mid.0 + (s * round + bend_s) * size.0 * 0.5, mid.1 + size.1 * (0.05 + h * hem), mid.2 + (t * round + bend_t) * size.2 * 0.5)
    };
    let face = |i: i32, j: i32| {
        let n = cross(place(i, j + 1) - place(i, j - 1), place(i + 1, j) - place(i - 1, j)).unit();
        if n.1 < 0. { n * -1. } else { n }
    };
    let (low, high) = around(&[k.at(mid.0, mid.1 + size.1 * 0.5, mid.2)], size.0.max(size.2) * 0.6);
    let mut corners = Vec::new();
    for i in 0..N {
        for j in 0..N {
            corners.extend([(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| (place(i, j), face(i, j))));
        }
    }
    tiny(k.b, (low, high), 0.01, paint, |batch| corners.into_iter().for_each(|(p, n)| emit(batch, p, n)));
}

/// A tea towel over the edge of a counter. `edge` is the middle of that edge, and the towel hangs
/// down on the side where `v` grows. How wide it is, how much of it lies and how much hangs.
pub fn draped(k: &mut Bench, edge: V, (wide, lies, hangs): (f32, f32, f32), cloth: Paint, stripe: u32) {
    const ACROSS: i32 = 28;
    const ALONG: i32 = 22;
    const BEND: f32 = 0.009;
    let dice: Vec<f32> = (0..8).map(|i| k.dice(i + 500)).collect();
    let quarter = BEND * std::f32::consts::FRAC_PI_2;
    let place = |i: i32, j: i32| {
        let s = i as f32 / ACROSS as f32 - 0.5;
        // Metres along the towel, 0 where it leaves the counter.
        let l = j as f32 / ALONG as f32 * (lies + quarter + hangs) - lies;
        let wave = (s * 15. + 6. * dice[0] + 1.2 * (s * 7. + 6. * dice[1]).sin()).sin();
        let (mut h, mut v);
        if l < 0. {
            (h, v) = (0.0025 + 0.0045 * (wave * 0.5 + 0.5) * (1. + 0.6 * (l * 30. + 6. * dice[2]).sin()), l);
        } else if l < quarter {
            let a = l / BEND;
            (h, v) = (0.0025 + BEND * (a.cos() - 1.), BEND * a.sin());
        } else {
            let down = l - quarter;
            // The longer it hangs, the deeper its folds.
            (h, v) = (0.0025 - BEND - down, BEND + (0.004 + 0.075 * down) * (wave * 0.5 + 0.5));
        }
        // Nobody laid it straight, and its corners hang lower.
        h -= if l > quarter { 0.05 * (l / hangs) * (s * s + 0.4 * s * (dice[3] - 0.5)) } else { 0. };
        v += if l < 0. { 0.035 * s * (dice[4] - 0.5) } else { 0. };
        let narrow = 1. - 0.10 * (l / hangs).max(0.);
        k.at(edge.0 + s * wide * narrow + 0.10 * l * (dice[5] - 0.5), edge.1 + h, edge.2 + v)
    };
    let out = (k.way(0., 1., 0.) + k.way(0., 0., 1.)).unit();
    let face = |i: i32, j: i32| {
        let n = cross(place(i, (j + 1).min(ALONG)) - place(i, (j - 1).max(0)), place(i + 1, j) - place(i - 1, j)).unit();
        if n.dot(out) < 0. { n * -1. } else { n }
    };
    let mut quads = Vec::new();
    for i in 0..ACROSS {
        // Two stripes near each long side.
        let at = i.min(ACROSS - 1 - i);
        let tint = if matches!(at, 2 | 4) { stripe } else { cloth.1 };
        for j in 0..ALONG {
            quads.push((tint, [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)].map(|(i, j)| (place(i, j), face(i, j)))));
        }
    }
    let bounds = around(&[k.at(edge.0, edge.1, edge.2)], wide.max(lies).max(hangs));
    tiny(k.b, bounds, 0.03, cloth, |batch| {
        for (tint, corners) in quads {
            batch.color(tint, cloth.2);
            corners.into_iter().for_each(|(p, n)| emit(batch, p, n));
        }
    });
}

/// Fork, knife and spoon. The handle points along `v`, towards the guest, and `foot` is where the
/// handle ends and the rest begins.
pub fn fork(k: &mut Bench, foot: V, paint: Paint) {
    let step = |v: f32, h: f32, w: f32, t: f32| (foot + V(0., h, v), w, t, 0.);
    forged(k, &[step(0.098, 0.0014, 0.0010, 0.0008), step(0.095, 0.0016, 0.0068, 0.0012), step(0.084, 0.0020, 0.0098, 0.0014), step(0.045, 0.0036, 0.0062, 0.0015), step(0., 0.0062, 0.0036, 0.0019), step(-0.030, 0.0082, 0.0038, 0.0018), step(-0.044, 0.0082, 0.0068, 0.0013), step(-0.055, 0.0070, 0.0114, 0.0010), step(-0.068, 0.0050, 0.0120, 0.0009), step(-0.070, 0.0048, 0.0118, 0.0002)], paint);
    for i in 0..4 {
        let u = (i as f32 - 1.5) * 0.0068;
        let tine = |v: f32, h: f32, w: f32| (foot + V(u, h, v), w, w * 0.6, 0.);
        forged(k, &[tine(-0.066, 0.0052, 0.0020), tine(-0.082, 0.0034, 0.0017), tine(-0.098, 0.0040, 0.0014), tine(-0.108, 0.0060, 0.0005)], paint);
    }
}
pub fn spoon(k: &mut Bench, foot: V, paint: Paint) {
    let step = |v: f32, h: f32, w: f32, t: f32, cup: f32| (foot + V(0., h, v), w, t, cup);
    forged(k, &[step(0.098, 0.0014, 0.0010, 0.0008, 0.), step(0.095, 0.0016, 0.0068, 0.0012, 0.), step(0.084, 0.0020, 0.0098, 0.0014, 0.), step(0.045, 0.0036, 0.0062, 0.0015, 0.), step(0., 0.0062, 0.0036, 0.0019, 0.), step(-0.034, 0.0080, 0.0038, 0.0017, 0.), step(-0.042, 0.0070, 0.0085, 0.0009, 0.0014), step(-0.054, 0.0036, 0.0158, 0.0006, 0.0040), step(-0.070, 0.0014, 0.0196, 0.0006, 0.0060), step(-0.086, 0.0018, 0.0178, 0.0006, 0.0050), step(-0.097, 0.0042, 0.0110, 0.0006, 0.0022), step(-0.102, 0.0060, 0.0010, 0.0004, 0.)], paint);
}
pub fn knife(k: &mut Bench, foot: V, paint: Paint) {
    let step = |v: f32, u: f32, w: f32, t: f32| (foot + V(u, 0.0046, v), w, t, 0.);
    forged(k, &[step(0.100, 0., 0.0020, 0.0015), step(0.098, 0., 0.0072, 0.0036), step(0.070, 0., 0.0086, 0.0044), step(0.030, 0., 0.0072, 0.0040), step(0.004, 0., 0.0060, 0.0032), step(0., 0., 0.0058, 0.0014), step(-0.004, 0., 0.0084, 0.0009), step(-0.060, -0.0006, 0.0094, 0.0008), step(-0.096, 0.0002, 0.0086, 0.0008), step(-0.112, 0.0026, 0.0058, 0.0007), step(-0.121, 0.0060, 0.0008, 0.0005)], paint);
}

/// A thin rod between two places in the world.
pub fn thread(b: &mut Builder, a: V, c: V, r: f32, paint: Paint) {
    Bench::new(b, V(0., 0., 0.), 0.).wire(a, c, r, paint);
}

// --- Floors ---

/// What a floor is made of: boards that run from west to east, the way the grain runs in
/// hall.frag, or slabs in rows that are shifted against each other. How long and wide a piece
/// is (boards are up to a third shorter), and how many metres are between two of them.
#[derive(Clone, Copy)]
struct Pieces {
    boards: bool,
    size: (f32, f32),
    gap: f32,
}

/// A floor at height `y`: one face for every chunk, because each chunk knows only the lamps
/// close to it. Where one piece ends and the next begins is worked out by laid.glsl.
fn lay(b: &mut Builder, [w, e, n, s]: Area, y: f32, paint: Paint, pieces: Option<Pieces>) {
    let cuts = |from: f32, to: f32| {
        let mut at = vec![from];
        let mut k = (from / CHUNK).floor() * CHUNK + CHUNK;
        while k < to - 0.05 {
            if k > from + 0.05 {
                at.push(k);
            }
            k += CHUNK;
        }
        at.push(to);
        at
    };
    // The kind of surface is a whole number. What is added to it here says how to divide it up.
    let sort = pieces.map_or(0., |p| if p.boards { 0.25 } else { 0.375 });
    // Two floors next to each other must not be the same boards in the same order.
    let number = seed(V(w, y, n)).rem_euclid(30) as f32;
    let (xs, zs) = (cuts(w, e), cuts(n, s));
    for x in xs.windows(2) {
        for z in zs.windows(2) {
            let (low, high) = (V(x[0], y, z[0]), V(x[1], y, z[1]));
            let at = (low + high) * 0.5 + Y * 0.2;
            let shade = shelter(at);
            let cell = b.cell(at, low, high);
            let (batch, size) = (&mut cell.batch, high - low);
            if takes_light(paint.0) {
                let shape = Shape::Flat { p: low, u: Z * size.2, v: X * size.0, n: Y, step: bake::spacing(shade) };
                cell.patches.push(Patch { first: batch.count(), count: 4, shape });
            }
            batch.tex(paint.0 + sort, shade, 0.);
            batch.color(paint.1, paint.2);
            batch.normal(0., 1., 0.);
            batch.quad(low, Z * size.2, X * size.0);
            if let Some(p) = pieces {
                // A floor has no edges that could be worn, so there is room for this. All of it
                // is above 1, where no edge is close enough to be drawn as one.
                batch.rims([[1. + 4. * p.size.0, 1. + 4. * p.size.1, 1. + 100. * p.gap, 1. + number]; 4]);
            }
        }
    }
}

/// Floorboards from west to east. `size` is how long they are at most and how wide.
pub fn planks(b: &mut Builder, area: Area, y: f32, (wide, long): (f32, f32), paint: Paint) {
    lay(b, area, y, paint, Some(Pieces { boards: true, size: (long, wide), gap: 0.003 }));
}

/// Slabs of stone in rows that are shifted against each other, with `gap` metres between them.
pub fn slabs(b: &mut Builder, area: Area, y: f32, size: (f32, f32), gap: f32, paint: Paint) {
    lay(b, area, y, paint, Some(Pieces { boards: false, size, gap }));
}

/// One even surface: a carpet, moss, the bed of a gutter.
pub fn spread(b: &mut Builder, area: Area, y: f32, paint: Paint) {
    lay(b, area, y, paint, None);
}

// --- Walls ---

/// One side of a wall, or a part of it: its lower left corner as the room sees it.
#[derive(Clone, Copy)]
pub struct Face {
    pub p: V,
    pub right: V,
    pub out: V,
    pub wide: f32,
    pub tall: f32,
}
impl Face {
    /// The side of a box that looks towards `out`.
    pub fn of(s: &Block, out: V) -> Self {
        let right = cross(Y, out);
        let (h, wide) = (s.h, s.h.dot(right.abs()));
        Self { p: s.p + out * h.dot(out.abs()) - right * wide - Y * h.1, right, out, wide: wide * 2., tall: h.1 * 2. }
    }
    /// A point on it, `d` metres in front.
    pub fn at(&self, x: f32, y: f32, d: f32) -> V {
        self.p + self.right * x + Y * y + self.out * d
    }
    /// The part of it that belongs to a room. Walls run on past the corners of a room, and
    /// what lies behind them is none of its business.
    pub fn within(&self, [w, e, n, s]: Area) -> Option<Face> {
        let mid = self.at(self.wide * 0.5, 0., 0.3);
        let (from, to, ahead) = if self.right.0.abs() > 0.5 {
            ((self.p.0 - w) * self.right.0, (self.p.0 - e) * self.right.0, mid.2 > n && mid.2 < s)
        } else {
            ((self.p.2 - n) * self.right.2, (self.p.2 - s) * self.right.2, mid.0 > w && mid.0 < e)
        };
        // Both ends of the room, measured along the wall.
        let (a, b) = ((-from).min(-to).max(0.), (-from).max(-to).min(self.wide));
        (ahead && b - a > 0.08).then(|| Face { p: self.at(a, 0., 0.), wide: b - a, ..*self })
    }
    /// The part between two heights above the floor `ground`.
    pub fn band(&self, ground: f32, from: f32, to: f32) -> Option<Face> {
        let (low, high) = ((ground + from).max(self.p.1), (ground + to).min(self.p.1 + self.tall));
        (high - low > 0.05).then(|| Face { p: V(self.p.0, low, self.p.2), tall: high - low, ..*self })
    }
}

/// A leaf of wood, stone or leather in front of a wall. `p` is its lower left corner on the
/// wall, `u` and `v` its edges, `d` how far it stands out. The edges are broken, because an
/// edge without a thin line of light looks like paper.
pub fn leaf(b: &mut Builder, p: V, u: V, v: V, d: f32, paint: Paint) {
    leaf_among(b, p, (u, v), d, paint, [true; 4]);
}

/// The same, for one that stands in a row with others: `open` says at which of its edges its
/// side can be seen (lower, right, upper, left). At the others is just a joint.
fn leaf_among(b: &mut Builder, p: V, (u, v): (V, V), d: f32, paint: Paint, open: [bool; 4]) {
    let n = cross(u, v).unit();
    let end = p + u + v;
    let low = V(p.0.min(end.0), p.1.min(end.1), p.2.min(end.2));
    let high = V(p.0.max(end.0), p.1.max(end.1), p.2.max(end.2));
    let at = (p + end) * 0.5 + n * 0.1;
    let shade = shelter(at);
    let cell = b.cell(at, low, high);
    let batch = &mut cell.batch;
    let first = batch.count();
    batch.tex(paint.0, shade, 0.);
    batch.color(paint.1, paint.2);
    batch.normal(n.0, n.1, n.2);
    batch.quad(p + n * d, u, v);
    // hall.frag draws the worn edges. It wants to know how far away they are along the axes of
    // the world, in this order.
    let a = n.abs();
    let (across, along) = (V(a.2, a.0, a.1), V(a.1, a.2, a.0));
    if a.0.max(a.1).max(a.2) > 0.999 {
        batch.rims([p, p + u, end, p + v].map(|q| [(q - low).dot(across), (high - q).dot(across), (q - low).dot(along), (high - q).dot(along)]));
    }
    let sides = [(p, u, v * -1.), (p + u, v, u), (end, u * -1., v), (p + v, v * -1., u * -1.)];
    for ((start, along, out), _) in sides.into_iter().zip(open).filter(|(_, open)| *open) {
        let out = out.unit();
        batch.normal(out.0, out.1, out.2);
        batch.quad(start, along, n * d);
    }
    if takes_light(paint.0) {
        let shape = Shape::Flat { p: p + n * d, u, v, n, step: bake::spacing(shade) };
        cell.patches.push(Patch { first, count: batch.count() - first, shape });
    }
}

/// How a wall is dressed.
pub struct Dress {
    /// Heights above the floor where one row of leaves ends and the next begins.
    pub rows: &'static [f32],
    /// About how wide a leaf is, and how far it stands out: wood 18 millimetres, wallpaper two.
    pub wide: f32,
    pub deep: f32,
    pub paint: Paint,
    /// Skirting board, and the thin strip of metal in the joints between the rows. A strip of the
    /// same paint as the leaves is none.
    pub foot: Paint,
    pub strip: Paint,
}

/// Leaves of wood in front of one side of a wall, with a skirting board. Works on every box a
/// wall was cut into by its doors and windows, so nothing has to know where those are.
pub fn panel(b: &mut Builder, f: &Face, ground: f32, dress: &Dress) {
    if f.wide < 0.12 {
        return;
    }
    if let Some(q) = f.band(ground, 0., 0.13).filter(|_| dress.rows[0] < 0.2) {
        leaf(b, q.p, q.right * q.wide, Y * q.tall, 0.026, dress.foot);
    }
    let n = (f.wide / dress.wide).round().max(1.);
    let each = f.wide / n;
    for (k, rows) in dress.rows.windows(2).enumerate() {
        let Some(q) = f.band(ground, rows[0], rows[1]) else { continue };
        for i in 0..n as i32 {
            let r = |j: i32| dice(seed(q.p) * 3 + i * 13 + j);
            // The 3 that marks smooth things (`plain`) is no gloss and must not be varied with it.
            let gloss = if dress.paint.2 > 2.5 { 3. + ((dress.paint.2 - 3.) * (0.75 + 0.55 * r(1))).min(1.25) } else { dress.paint.2 * (0.9 + 0.25 * r(1)) };
            let paint = Paint(dress.paint.0, toned(dress.paint.1, 0.84 + 0.30 * r(0)), gloss);
            let open = [k == 0, i + 1 == n as i32, k + 2 == dress.rows.len(), i == 0];
            leaf_among(b, q.at(each * i as f32 + 0.004, 0.004, 0.), (q.right * (each - 0.008), Y * (q.tall - 0.008)), dress.deep, paint, open);
        }
    }
    // The strips cover the joints. Not at the very top and bottom, and stone has none.
    if (dress.strip.0, dress.strip.1) == (dress.paint.0, dress.paint.1) {
        return;
    }
    for h in &dress.rows[1..dress.rows.len() - 1] {
        if let Some(q) = f.band(ground, h - 0.007, h + 0.007).filter(|q| q.tall > 0.013) {
            leaf(b, q.p, q.right * q.wide, Y * q.tall, dress.deep + 0.003, dress.strip);
        }
    }
}

/// Battens below a ceiling at height `y`, from west to east. Only what can be seen from below.
pub fn battens(b: &mut Builder, [w, e, n, s]: Area, y: f32, (wide, deep, pitch): (f32, f32, f32), paint: Paint) {
    let count = ((s - n) / pitch).floor() as i32;
    let start = seed(V(w, y, n));
    let shade = shelter(V((w + e) * 0.5, y - 0.3, (n + s) * 0.5));
    let mut from = w;
    while from < e - 0.01 {
        let to = ((from / CHUNK + 0.001).floor() * CHUNK + CHUNK).min(e);
        // One heap per chunk, so that they share a place on the light map.
        let mut heaps = std::collections::BTreeMap::<i32, Vec<(f32, i32)>>::new();
        for i in 0..count {
            let z = n + pitch * (i as f32 + 0.5);
            heaps.entry((z / CHUNK).floor() as i32).or_default().push((z, i));
        }
        for heap in heaps.values() {
            let (z0, z1) = (heap[0].0 - wide * 0.5, heap[heap.len() - 1].0 + wide * 0.5);
            let (low, high) = (V(from, y - deep, z0), V(to, y, z1));
            let cell = b.cell(V((from + to) * 0.5, y - deep - 0.1, heap[0].0), low, high);
            let batch = &mut cell.batch;
            let first = batch.count();
            batch.tex(paint.0, shade, 0.);
            for &(z, i) in heap {
                batch.color(toned(paint.1, 0.8 + 0.4 * dice(start + i)), paint.2);
                let (p, long) = (V(from, y - deep, z - wide * 0.5), X * (to - from));
                batch.normal(0., -1., 0.);
                batch.quad(p, long, Z * wide);
                batch.normal(0., 0., -1.);
                batch.quad(p, Y * deep, long);
                batch.normal(0., 0., 1.);
                batch.quad(p + Z * wide, long, Y * deep);
            }
            let shape = Shape::Flat { p: low, u: X * (to - from), v: Z * (z1 - z0), n: Y * -1., step: bake::spacing(shade) };
            cell.patches.push(Patch { first, count: batch.count() - first, shape });
        }
        from = to;
    }
}

/// A duct or a girder below the ceiling at height `top`, boxed in with wood.
pub fn boxed(b: &mut Builder, s: &Block, top: f32) {
    let (low, high) = (s.p - s.h, s.p + s.h);
    let along = if s.h.0 > s.h.2 { X } else { Z };
    b.slab(low, high, Paint(WOOD, 0x34271c, 0.7));
    let long = s.h.dot(along) * 2.;
    let n = (long / 1.75).round().max(1.);
    for i in 0..=n as i32 {
        // Straps of brass where one length of wood ends, each held by two rods.
        let p = low + along * (long * i as f32 / n - 0.02).clamp(0., long - 0.04);
        let over = V(0.006, 0.006, 0.006) - along * 0.006;
        b.slab(p - over, p + along * 0.04 + (high - low) - along * long + over, BRASS);
        if i % 2 == 0 {
            for q in [p, p + (high - low) - along * long - Y * (s.h.1 * 2.)] {
                let q = q + along * 0.02;
                thread(b, V(q.0, high.1, q.2), V(q.0, top, q.2), 0.008, Paint(PLATE, 0x6e5a34, 1.));
            }
        }
    }
}

// --- What stands on shelves ---

const BINDINGS: [u32; 12] = [
    0x3a1a16, 0x232c1e, 0x2e2014, 0x141416, 0x1a2230, 0x56401f, 0x41241a, 0x2b2b28, 0x4c1d1c, 0x5d5342, 0x1d2a2a, 0x33201c,
];

/// A row of books on a board. `f` is the opening of the shelf: its lower left corner, how wide
/// and how high it is. `deep` is how far the back is behind it.
pub fn books(b: &mut Builder, f: &Face, deep: f32, full: f32) {
    let (at, size) = (f.at(f.wide * 0.5, f.tall * 0.5, 0.1), f.right.abs() * f.wide + Y * f.tall + f.out.abs() * deep);
    b.round(at, size, LEATHER, |batch| {
        for Spine { x, w, tall, tint, one } in spines(f, full) {
            let r = |j: i32| dice(one + j);
            let d = 0.020 + 0.035 * r(8);
            let lean = if r(9) > 0.93 { 0.10 } else { (r(10) - 0.5) * 0.02 };
            let up = (Y + f.right * lean).unit();
            let foot = f.at(x, 0.001, -d);
            let (right, back) = (f.right, f.out * -(deep - d - 0.02).min(0.15 + 0.06 * r(11)));
            batch.color(tint, 0.75 + 0.4 * r(12));
            // The spine is round, so it is two strips whose normals look apart.
            let bulge = f.out * (w * 0.16);
            let mid = foot + right * (w * 0.5) + bulge;
            for (a, c, na, nc) in [
                (foot, mid, (f.out - right * 0.8).unit(), f.out),
                (mid, foot + right * w, f.out, (f.out + right * 0.8).unit()),
            ] {
                for (p, n) in [(a, na), (c, nc), (c + up * tall, nc), (a + up * tall, na)] {
                    emit(batch, p, n);
                }
            }
            // Both boards, where the neighbours are shorter or have gone.
            for (p, n) in [(foot, right * -1.), (foot + right * w, right)] {
                batch.normal(n.0, n.1, n.2);
                batch.quad(p, back, up * tall);
            }
            // Pages, seen from above.
            batch.color(0x6e6552, 1.);
            batch.normal(0., 1., 0.);
            batch.quad(foot + up * (tall - 0.004), right * w, back);
            // Gold on the back of the better ones.
            if r(13) > 0.45 {
                batch.color(if r(14) > 0.3 { 0x8e7033 } else { 0x6e6552 }, 0.5);
                batch.normal(f.out.0, f.out.1, f.out.2);
                for h in [0.12, 0.17, 0.80] {
                    let size = if h == 0.80 && r(15) > 0.5 { 0.07 } else { 0.006 };
                    batch.quad(foot + bulge * 1.12 + right * (w * 0.14) + up * (tall * h), right * (w * 0.72), up * size);
                }
            }
        }
    });
}

/// One book of a row: where it begins, counted from the left, how thick and how tall it is, its
/// colour, and its number for the dice.
pub struct Spine {
    pub x: f32,
    pub w: f32,
    pub tall: f32,
    pub tint: u32,
    pub one: i32,
}
/// The books of the row in the opening `f`, of which `full` is filled. By itself, so that
/// whoever lays something on top of a row can ask how high it is there.
pub fn spines(f: &Face, full: f32) -> Vec<Spine> {
    let start = seed(f.p) * 7;
    let mut x = 0.004;
    let mut k = 0;
    // In sets now and then: the same colour and height for a while.
    let (mut same, mut tint, mut tall) = (0, 0, 0.);
    let mut all = Vec::new();
    while x < f.wide - 0.02 {
        let one = start + k * 19;
        let r = |j: i32| dice(one + j);
        k += 1;
        if k > 220 {
            break;
        }
        if same == 0 {
            same = if r(0) > 0.72 { 3 + (r(1) * 9.) as i32 } else { 1 };
            tint = toned(BINDINGS[(r(2) * 11.99) as usize], 0.75 + 0.5 * r(3));
            tall = f.tall * (0.60 + 0.33 * r(4));
        }
        same -= 1;
        let thick = 0.018 + 0.034 * r(5) * r(5);
        // Somebody took one out, or a few have fallen over.
        if r(6) > 0.965 || x > f.wide * full {
            x += 0.05 + 0.10 * r(7);
            continue;
        }
        let w = thick.min(f.wide - x);
        all.push(Spine { x, w, tall, tint, one });
        x += w + 0.0012;
    }
    all
}

/// A bottle on its foot: `sort` picks the shape, the colour and the label. It has a front, towards
/// the room (`v` of the bench).
///
/// `seen` tells how much of it anybody will ever see.
pub fn bottle(k: &mut Bench, foot: V, sort: i32, seen: Seen) {
    let r = |j: i32| dice(sort * 37 + j);
    // Glass has hardly a colour of its own. What one sees is what shines through it and what it
    // mirrors, so the body is nearly black and the rest is light.
    let kind = (r(0) * 7.99) as usize;
    let glass = [0x1c0f04, 0x07100a, 0x2a1604, 0x0c0a08, 0x14110d, 0x240d04, 0x16191b, 0x06100f][kind];
    let through = [0x3a1a04, 0x061c0e, 0x4a2404, 0x120e0a, 0x2a1c0c, 0x3c1004, 0x1a2024, 0x06201c][kind];
    let paint = plain(toned(glass, 0.8 + 0.7 * r(1)), 0.09);
    let (w, h) = (0.034 + 0.012 * r(2), 0.24 + 0.09 * r(3));
    let shoulder = h * [0.62, 0.70, 0.55][(r(4) * 2.99) as usize];
    let neck = w * [0.30, 0.38, 0.34][(r(4) * 2.99) as usize];
    let mut turn = |profile: &[(f32, f32)], paint: Paint, sides: usize| match seen {
        Seen::Around => k.lathe(foot, profile, paint, sides * 2),
        Seen::Front => front_of(k, foot, profile, paint, sides),
        Seen::Little => front_of(k, foot, profile, paint, 4),
    };
    turn(&[(w, 0.), (w, shoulder), (w * 0.72, shoulder + h * 0.09), (neck, shoulder + h * 0.17), (neck, h * 0.92)], paint, 6);
    let cap = [0x8a6a30, 0x141414, 0x5a1410, 0x3c2a1a][(r(5) * 3.99) as usize];
    turn(&[(neck * 1.18, h * 0.90), (neck * 1.22, h), (0.001, h + 0.001)], plain(cap, 0.5), 4);
    // The label goes around most of it and has a darker band.
    let label = if r(6) > 0.25 { (shoulder * (0.22 + 0.1 * r(7)), shoulder * (0.62 + 0.2 * r(8))) } else { (shoulder * 0.5, shoulder * 0.5) };
    let (low, high) = label;
    let paper = [0x8a7c5e, 0x2a221c, 0x9a917c, 0x6a5636, 0x4a120e][(r(9) * 4.99) as usize];
    if high > low {
        turn(&[(w + 0.0008, low), (w + 0.0008, high)], plain(paper, 0.9), 6);
    }
    if matches!(seen, Seen::Little) {
        return;
    }
    if high > low {
        let line = low + (high - low) * 0.62;
        turn(&[(w + 0.0014, line), (w + 0.0014, line + 0.012)], plain(toned(paper, if r(10) > 0.5 { 0.35 } else { 1.5 }), 0.8), 6);
    }
    // Light through what is left in it, and the thin line that every lamp draws down one side.
    let left = shoulder * (0.35 + 0.65 * r(11));
    let mut strip = |u: f32, (a, c): (f32, f32), wide: f32, v: f32, tint: u32| {
        if c - a > 0.006 {
            let (p, right, up, out) = (k.at(foot.0 + u - wide * 0.5, foot.1 + a, foot.2 + v), k.way(wide, 0., 0.), k.way(0., c - a, 0.), k.way(0., 0., 1.));
            k.b.round(p + (right + up) * 0.5, right.abs() + up.abs(), GLOW, |batch| {
                batch.color(tint, 1.);
                batch.normal(out.0, out.1, out.2);
                batch.quad(p, right, up);
            });
        }
    };
    let through = toned(through, 0.7 + 0.5 * r(12));
    strip(w * 0.06, (0.012, low.min(left)), w * 1.0, w * 0.97, through);
    strip(w * 0.06, (high, left), w * 1.0, w * 0.97, through);
    for part in [(0.012, low - 0.002), (high + 0.002, shoulder)] {
        strip(-w * 0.60, part, w * 0.07, w * 0.82, 0x5c4c36);
    }
    strip(-neck * 0.45, (shoulder + h * 0.18, h * 0.89), neck * 0.2, neck * 0.92, 0x4a3c2a);
}

/// Where a bottle stands: on a table, on a shelf, or on a shelf behind others.
#[derive(Clone, Copy)]
pub enum Seen {
    Around,
    Front,
    Little,
}

/// The half of something turned that looks into the room. The other half has never been seen
/// by anybody.
fn front_of(k: &mut Bench, foot: V, profile: &[(f32, f32)], paint: Paint, sides: usize) {
    let (p, right, up, front) = (k.at(foot.0, foot.1, foot.2), k.way(1., 0., 0.), k.way(0., 1., 0.), k.way(0., 0., 1.));
    let wide = profile.iter().map(|q| q.0).fold(0., f32::max);
    let tall = profile[profile.len() - 1].1;
    let slope = |i: usize| {
        let (a, b) = (profile[i.saturating_sub(1)], profile[(i + 1).min(profile.len() - 1)]);
        let (dr, dh) = (b.0 - a.0, b.1 - a.1);
        let l = dr.hypot(dh).max(1e-6);
        (dh / l, -dr / l)
    };
    k.b.round(p + up * (tall * 0.5), V(wide * 2., tall, wide * 2.), paint.0, |batch| {
        batch.color(paint.1, paint.2);
        for i in 0..profile.len() - 1 {
            for j in 0..sides {
                for (row, turn) in [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)] {
                    // A little more than half, for whoever looks along the shelf.
                    let a = (turn as f32 / sides as f32 - 0.5) * 3.5;
                    let (out, (r, h), (no, nh)) = (right * a.sin() + front * a.cos(), profile[row], slope(row));
                    emit(batch, p + out * r + up * h, out * no + up * nh);
                }
            }
        }
    });
}

/// A round spot on a flat thing: a keyhole, the head of a screw. Three quads, seen from the front.
pub fn dot(b: &mut Builder, at: V, out: V, r: f32, paint: Paint) {
    let u = cross(out, if out.1.abs() < 0.9 { Y } else { X }).unit();
    let v = cross(out, u);
    tiny(b, around(&[at], r), r, paint, |batch| {
        batch.normal(out.0, out.1, out.2);
        let rim = |i: i32| {
            let a = std::f32::consts::TAU * i as f32 / 8.;
            at + (u * a.cos() + v * a.sin()) * r
        };
        for i in [1, 3, 5] {
            for p in [rim(0), rim(i), rim(i + 1), rim(i + 2)] {
                emit(batch, p, out);
            }
        }
    });
}

// --- Lamps ---

/// A lamp on a cable: `low` is the middle of its opening, `top` where the cable comes from.
/// The shade is a bell of metal, painted inside, with a bulb that really is in there.
pub fn pendant(b: &mut Builder, low: V, top: f32, r: f32, shell: Paint, glow: u32) {
    let mut k = Bench::new(b, low, 0.);
    let h = r * 0.95;
    k.lathe(
        V(0., 0., 0.),
        &[(r, 0.), (r * 0.99, 0.012), (r * 0.90, h * 0.42), (r * 0.62, h * 0.76), (r * 0.24, h * 0.95), (r * 0.16, h * 1.16), (0.012, h * 1.24)],
        shell,
        24,
    );
    // Inside: the same bell once more, a little smaller and bright from the bulb.
    k.lathe(V(0., 0., 0.), &[(r * 0.985, 0.003), (r * 0.88, h * 0.42), (r * 0.60, h * 0.74), (0.01, h * 0.80)], Paint(GLOW, toned(glow, 0.34), 1.), 20);
    k.lathe(V(0., 0., 0.), &[(0.004, h * 0.20), (0.030, h * 0.26), (0.036, h * 0.40), (0.018, h * 0.62)], Paint(GLOW, glow, 1.), 12);
    let cable = V(0., top - low.1, 0.);
    k.wire(V(0., h * 1.2, 0.), cable, 0.0045, plain(0x141210, 0.8));
    k.lathe(V(0., 0., 0.), &[(0.055, cable.1 - 0.03), (0.055, cable.1)], shell, 16);
}

/// A small tin can below the ceiling that throws its light straight down.
pub fn spot(b: &mut Builder, low: V, top: f32, glow: u32) {
    let mut k = Bench::new(b, low, 0.);
    let tin = metal(0x15161a, 0.9);
    k.lathe(V(0., 0., 0.), &[(0.040, 0.), (0.045, 0.004), (0.045, 0.13), (0.02, 0.14)], tin, 16);
    k.lathe(V(0., 0., 0.), &[(0.036, 0.018), (0.001, 0.0185)], Paint(GLOW, glow, 1.), 14);
    k.lathe(V(0., 0., 0.), &[(0.036, 0.018), (0.040, 0.)], tin, 14);
    if top > low.1 + 0.15 {
        k.wire(V(0., 0.13, 0.), V(0., top - low.1, 0.), 0.008, tin);
    }
}

/// A box of the level without its upper side. A floor of its own comes on top of it.
/// `finish` paints the other sides, `bed` is what shows in the gaps of that floor.
pub fn bed(b: &mut Builder, s: &Block, finish: &dyn Fn(V, f32, V) -> Paint, bed: &dyn Fn(f32, V) -> Paint) {
    let (low, high) = (s.p - s.h, s.p + s.h);
    let size = high - low;
    let middle = V(s.p.0, high.1 + 0.2, s.p.2);
    b.solids_for_light.push(bake::Solid::new(low, high, bed(shelter(middle), middle)));
    for (n, u, v) in [(X, Y, Z), (Y, Z, X), (Z, X, Y)] {
        for t in [-1., 1.] {
            let from = low + n * if t > 0. { size.dot(n) } else { 0. };
            let (u, v) = (u * size.dot(u), v * size.dot(v));
            if n == Y && t > 0. {
                b.face(from - Y * 0.004, u, v, n, bed);
            } else {
                b.face(from, u, v, n * t, &|shade, at| finish(n * t, shade, at));
            }
        }
    }
}

/// Cloth, plastic or canvas that hangs over something. `at(u, v)` says where every point of it
/// is, both from 0 to 1, and it is seen from both sides.
pub fn cloth(b: &mut Builder, (nu, nv): (i32, i32), paint: Paint, at: &dyn Fn(f32, f32) -> V) {
    let point = |i: i32, j: i32| at(i as f32 / nu as f32, j as f32 / nv as f32);
    let (mut low, mut high) = (point(0, 0), point(0, 0));
    for i in 0..=nu {
        for j in 0..=nv {
            let p = point(i, j);
            low = V(low.0.min(p.0), low.1.min(p.1), low.2.min(p.2));
            high = V(high.0.max(p.0), high.1.max(p.1), high.2.max(p.2));
        }
    }
    // The slope at a point, from its neighbours, so that folds look round.
    let normal = |i: i32, j: i32| {
        let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32);
        let (du, dv) = (0.4 / nu as f32, 0.4 / nv as f32);
        let n = cross(at(u + du, v) - at(u - du, v), at(u, v + dv) - at(u, v - dv));
        if n.len() > 1e-7 { n.unit() } else { Y }
    };
    b.round((low + high) * 0.5, high - low, paint.0, |batch| {
        batch.color(paint.1, paint.2);
        for i in 0..nu {
            for j in 0..nv {
                let ring = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
                // Two layers with a millimetre between them. In the same place the depth buffer
                // would pick one or the other for every field, and the cloth would get stripes.
                for side in [1., -1.] {
                    for (a, c) in ring {
                        let n = normal(a, c) * side;
                        emit(batch, point(a, c) + n * 0.0012, n);
                    }
                }
            }
        }
    });
}

/// A canvas over a stack that is `half` as wide and deep and `tall`, with folds where it falls.
pub fn tarpaulin(b: &mut Builder, foot: V, half: (f32, f32), (tall, hem): (f32, f32), paint: Paint, sort: i32) {
    let turn = std::f32::consts::TAU;
    cloth(b, (72, 14), paint, &|u, v| {
        let a = u * turn;
        let (s, c) = a.sin_cos();
        // How far it is to the edge of the stack in this direction, with round corners.
        let edge = 1. / ((c / half.0).abs().powf(7.) + (s / half.1).abs().powf(7.)).powf(1. / 7.);
        let fold = (a * 9. + sort as f32).sin() * 0.6 + (a * 17. + 2. * sort as f32).sin() * 0.4;
        let on = (v / 0.5).min(1.);
        let down = ((v - 0.5) / 0.5).max(0.);
        // What lies below shows through: a few soft bumps on the top.
        let bump = 0.022 * (c * edge * on * 14. + sort as f32).sin() * (s * edge * on * 13.).cos();
        let sag = 0.05 * on.powi(6);
        let out = edge * on + down * (0.035 + 0.05 * fold * down.sqrt());
        let drop = (tall - hem) * (1. + 0.12 * (a * 3. + sort as f32).sin()) * down;
        foot + V(c * out, tall + bump * (1. - down) - sag - drop, s * out)
    });
}

/// Water that lies: a flat patch with a lobed outline.
pub fn puddle(b: &mut Builder, mid: V, (w, d): (f32, f32), paint: Paint, sort: i32) {
    b.round(mid + Y * 0.1, V(w * 2.6, 0.01, d * 2.6), paint.0, |batch| {
        batch.color(paint.1, paint.2);
        batch.normal(0., 1., 0.);
        const N: i32 = 26;
        let at = |i: i32| {
            let a = (i % N) as f32 * std::f32::consts::TAU / N as f32;
            let r = 0.86 + 0.16 * (a * 2. + dice(sort * 3) * 6.).sin() + 0.12 * (a * 3. + dice(sort * 3 + 1) * 6.).sin() + 0.07 * (a * 5. + dice(sort * 3 + 2) * 6.).sin();
            mid + V(a.cos() * r * w, 0., a.sin() * r * d)
        };
        for i in 0..N / 2 {
            for q in [mid, at(i * 2 + 2), at(i * 2 + 1), at(i * 2)] {
                batch.vertex(q);
            }
        }
    });
}
