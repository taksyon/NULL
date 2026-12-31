//! Market Row in detail: shop fronts, windows, doors, awnings, signs, washing, and the
//! furniture that belongs to its shops. What is solid is in eastside.rs.
//!
//! All measures along a wall are plain world coordinates. So a window at `t = 9.5` in the
//! south wall sits at x 9.5, and one in the west wall at z 9.5.
use super::breeze::Hanging;
use super::fittings::{skin::*, Builder, Paint};
use super::*;
use crate::level::eastside::{self, Fit, BALCONY, FITTED, GALLERY, ROOMS, UP};

const FRAME: Paint = Paint(PLATE, 0x2a2f33, 1.);
const RUST: Paint = Paint(PLATE, 0x5a3d2c, 1.);
const BLACK: Paint = Paint(PLATE, 0x0b0d10, 1.);
const CHROME: Paint = Paint(PLATE, 0x8d9296, 0.5);
/// Added to the gloss of cloth: it has no painted lines, chipped edges or streaks of rain
/// like the walls that share its shader (hall.frag).
const CLOTH: f32 = 3.;
const WARM: u32 = 0xffb060;
const CYAN: u32 = 0x38d8ff;
const GREEN: u32 = 0x4fe08a;
const RED: u32 = 0xff5038;

fn chance(i: i32) -> f32 {
    ((i as f32 * 37.71).sin() * 5317.3).fract().abs()
}
fn pick<T: Copy>(list: &[T], i: i32) -> T {
    list[((chance(i) * list.len() as f32) as usize).min(list.len() - 1)]
}

// ---------------------------------------------------------------------------
// Walls and floors
// ---------------------------------------------------------------------------

/// Paint for the walls and floors of the houses. `p` is a point just in front of the face.
pub(super) fn finish(kind: Kind, n: V, p: V) -> Paint {
    if kind == Kind::Grid {
        return Paint(TREAD, 0x43474a, 1.);
    }
    if let Some(i) = ROOMS.iter().position(|r| r.holds(p)) {
        return indoors(i, kind, n);
    }
    if n.1 > 0.5 {
        // Roofs and terraces: felt, tiles, and bare screed on the gallery.
        let tile = p.1 < 4.5 && p.2 > 11. && p.0 < 13.5;
        return if tile { Paint(MOSAIC, 0x55584f, 1.) } else { Paint(CONCRETE, 0x45443f, 1.) };
    }
    if n.1 < -0.5 {
        return Paint(PLASTER, 0x4a4842, 1.1);
    }
    if kind == Kind::Concrete {
        return Paint(CONCRETE, 0x4a4b49, 1.);
    }
    // Every house was built, and patched, by somebody else.
    let (storey, z) = ((p.1 / 4.).floor() as i32, p.2);
    match storey {
        0 if z > 10.9 => Paint(PLASTER, 0x54493c, 1.05),
        0 if z > -1.5 => Paint(BRICK, 0x54433a, 1.),
        0 if z > -10.7 => Paint(PLASTER, 0x596059, 1.05),
        0 => Paint(BRICK, 0x443a37, 1.),
        1 if z > 11. => Paint(RIBBED, 0x4c4238, 1.),
        1 if z > 4.8 => Paint(PLASTER, 0x46564e, 1.05),
        1 if z > -1.5 => Paint(TILES, 0x5c6a6c, TINY + 0.9),
        1 if z > -10.7 => Paint(BRICK, 0x574339, 1.),
        1 => Paint(PLASTER, 0x5b4a40, 1.05),
        2 if z > -1.5 => Paint(RIBBED, 0x3c4a4e, 1.),
        2 | 3 if z > -10.7 => Paint(BRICK, 0x4a3b34, 1.),
        3 => Paint(PLASTER, 0x4b4a44, 1.05),
        _ => Paint(BRICK, 0x453833, 1.),
    }
}

fn indoors(room: usize, kind: Kind, n: V) -> Paint {
    use eastside::*;
    if kind == Kind::Wood {
        return Paint(WOOD, if n.1 > 0.5 { 0x4b3526 } else { 0x56402e }, 0.9);
    }
    if n.1 > 0.5 {
        return match kind {
            Kind::Carpet => Paint(CARPET, 0x4a3036, 1.),
            Kind::Tile if room == CLINIC => Paint(MOSAIC, 0x67726f, 0.7),
            Kind::Tile => Paint(MOSAIC, 0x5a5a50, 0.85),
            _ => Paint(CONCRETE, 0x4a4944, 1.),
        };
    }
    if n.1 < -0.5 {
        return Paint(PLASTER, [0x3d352c, 0x4a463d, 0x3e403c, 0x3a3029, 0x5d6360, 0x3a3a37, 0x54493a, 0x4a444c, 0x43443f, 0x36342e][room], 1.1);
    }
    match room {
        DINER => Paint(PLASTER, 0x6a4a32, 1.),
        KITCHEN => Paint(TILES, 0x81867c, 0.75),
        ARCADE => Paint(TILES, 0x4d5a58, NARROW + 0.95),
        PAWN => Paint(PLASTER, 0x5a3b34, 1.),
        CLINIC => Paint(TILES, 0x76898a, PLATES + 0.75),
        COOK => Paint(PLASTER, 0x70563a, 1.),
        HOTEL => Paint(PLASTER, 0x575064, 1.),
        HALL => Paint(PLASTER, 0x44534c, 1.05),
        REPAIR => Paint(PLASTER, 0x4e4c40, 1.1),
        _ => Paint(BRICK, 0x4a3e39, 1.),
    }
}

/// A round bar. Thin ones need fewer sides, and there are many of them.
fn rod(b: &mut Builder, a: V, z: V, r: f32, skin: f32, tint: u32) {
    let sides = if r < 0.021 { 5 } else if r < 0.07 { 8 } else { 14 };
    let size = (z - a).abs() + V(r, r, r) * 2.;
    b.round((a + z) * 0.5, size, skin, |batch| tube(batch, a, z, r, r, tint, sides));
}

/// One face of a wall, in world coordinates.
#[derive(Clone, Copy)]
struct Wall {
    out: V,
    at: f32,
}
const fn west(at: f32) -> Wall {
    Wall { out: V(-1., 0., 0.), at }
}
const fn east(at: f32) -> Wall {
    Wall { out: X, at }
}
const fn south(at: f32) -> Wall {
    Wall { out: Z, at }
}
const fn north(at: f32) -> Wall {
    Wall { out: V(0., 0., -1.), at }
}
impl Wall {
    fn at(&self, t: f32, y: f32, d: f32) -> V {
        if self.out.0 != 0. { V(self.at + self.out.0 * d, y, t) } else { V(t, y, self.at + self.out.2 * d) }
    }
    /// The direction in which text is read.
    fn right(&self) -> V {
        V(self.out.2, 0., -self.out.0)
    }
    fn along(&self) -> V {
        self.right().abs()
    }
    /// A carpenter's bench in front of this wall, with its foot at `t` and `y`.
    fn bench<'a>(&self, b: &'a mut Builder, t: f32, y: f32) -> carpenter::Bench<'a> {
        carpenter::Bench::new(b, self.at(t, y, 0.), self.out.0.atan2(self.out.2).to_degrees())
    }
    /// A box between two points given as (along the wall, height, distance).
    fn slab(&self, b: &mut Builder, a: (f32, f32, f32), z: (f32, f32, f32), paint: Paint) {
        let (p, q) = (self.at(a.0, a.1, a.2), self.at(z.0, z.1, z.2));
        let low = V(p.0.min(q.0), p.1.min(q.1), p.2.min(q.2));
        b.slab(low, low + (q - p).abs(), paint);
    }
    fn rod(&self, b: &mut Builder, a: (f32, f32, f32), z: (f32, f32, f32), r: f32, tint: u32) {
        rod(b, self.at(a.0, a.1, a.2), self.at(z.0, z.1, z.2), r, PLATE, tint);
    }
    /// Keep the boxes and cables of wiring.rs off this part of the wall.
    fn taken(&self, b: &mut Builder, a: (f32, f32), z: (f32, f32)) {
        let (p, q) = (self.at(a.0, a.1, 0.), self.at(z.0, z.1, 0.));
        b.busy.push(Block { p: (p + q) * 0.5, h: (q - p).abs() * 0.5 + self.out.abs() * 0.12, kind: Kind::City });
    }
    /// Text painted on the wall, which does not glow.
    fn paint(&self, b: &mut Builder, t: f32, y: f32, d: f32, s: &str, size: f32, tint: u32) {
        signwriter::write(&mut self.bench(b, t, y), Z * d, s, size, tint, if size > 0.02 { 0.55 } else { 0.2 });
    }
    /// Glowing text with its middle at `t` and its upper edge at `y`.
    fn text(&self, b: &mut Builder, t: f32, y: f32, d: f32, s: &str, size: f32, color: u32) {
        if neon::find(s).is_none() {
            return signwriter::display(&mut self.bench(b, t, y), Z * d, s, size, color);
        }
        let wide = (s.len() as f32 * 6. - 1.) * size;
        b.letters(self.at(t, y, d) - self.right() * (wide * 0.5), self.right(), s, size, color);
    }
}

// ---------------------------------------------------------------------------
// Parts of a front
// ---------------------------------------------------------------------------

/// A frame around an opening that starts at `y` and is `tall` high.
fn frame(b: &mut Builder, w: Wall, t: f32, y: f32, wide: f32, tall: f32, paint: Paint) {
    let h = wide * 0.5;
    w.taken(b, (t - h - 0.1, y), (t + h + 0.1, y + tall + 0.1));
    for s in [-1f32, 1.] {
        w.slab(b, (t + s * h, y, -0.02), (t + s * (h + 0.1), y + tall + 0.1, 0.06), paint);
    }
    w.slab(b, (t - h, y + tall, -0.02), (t + h, y + tall + 0.1, 0.06), paint);
}

/// What is behind a pane.
#[derive(Clone, Copy, PartialEq)]
enum Style {
    Plain,
    Bars,
    /// A cloth half drawn.
    Curtain,
    /// Slats that let light through in lines.
    Blind,
    /// Boarded up.
    Shut,
}

/// A window on a wall that has nothing behind it. `y` is the lower edge.
#[allow(clippy::too_many_arguments)]
fn window(b: &mut Builder, w: Wall, t: f32, y: f32, wide: f32, tall: f32, light: u32, style: Style) {
    let h = wide * 0.5;
    w.taken(b, (t - h - 0.12, y - 0.1), (t + h + 0.12, y + tall + 0.17));
    w.slab(b, (t - h, y, 0.), (t + h, y + tall, 0.012), Paint(WINDOW, light, 1.));
    let wood = pick(&[0x3a2f27, 0x2a2f33, 0x3f4a44, 0x47382c], (t * 7. + y * 3.) as i32);
    let frame = Paint(PLASTER, wood, 0.9);
    for s in [-1f32, 1.] {
        w.slab(b, (t + s * h, y - 0.02, 0.), (t + s * (h - 0.07), y + tall + 0.02, 0.07), frame);
    }
    w.slab(b, (t - h, y + tall - 0.07, 0.), (t + h, y + tall, 0.07), frame);
    w.slab(b, (t - h, y, 0.), (t + h, y + 0.07, 0.07), frame);
    // One upright in the middle, and one bar across the upper third.
    w.slab(b, (t - 0.025, y, 0.), (t + 0.025, y + tall, 0.05), frame);
    w.slab(b, (t - h, y + tall * 0.68, 0.), (t + h, y + tall * 0.68 + 0.045, 0.05), frame);
    // Sill and lintel.
    w.slab(b, (t - h - 0.12, y - 0.1, 0.), (t + h + 0.12, y - 0.01, 0.15), Paint(CONCRETE, 0x54534d, 1.));
    w.slab(b, (t - h - 0.08, y + tall + 0.02, 0.), (t + h + 0.08, y + tall + 0.17, 0.05), Paint(CONCRETE, 0x4b4a46, 1.));
    match style {
        Style::Plain => {}
        Style::Bars => {
            let whole = std::mem::replace(&mut b.fine, true);
            let n = (wide / 0.16) as i32;
            for i in 1..n {
                let u = t - h + wide * i as f32 / n as f32;
                w.rod(b, (u, y, 0.11), (u, y + tall, 0.11), 0.009, 0x39322c);
            }
            for v in [0.2, 0.8] {
                w.slab(b, (t - h, y + tall * v, 0.1), (t + h, y + tall * v + 0.025, 0.12), RUST);
            }
            b.fine = whole;
        }
        Style::Curtain => {
            let tint = pick(&[0x6a4438, 0x44545c, 0x5e5a48, 0x51404e], (t * 13. + y) as i32);
            let side = if chance((t * 5.) as i32) > 0.5 { 1f32 } else { -1. };
            for k in 0..5 {
                let a = t + side * (h - 0.08 - k as f32 * 0.1);
                w.slab(b, (a, y + 0.07, 0.014), (a - side * 0.085, y + tall - 0.07, 0.02 + 0.008 * (k % 2) as f32), Paint(CARPET, tint, 1. + CLOTH));
            }
        }
        Style::Blind => {
            let n = (tall * 0.62 / 0.075) as i32;
            for i in 0..n {
                let v = y + tall - 0.09 - i as f32 * 0.075;
                w.slab(b, (t - h + 0.08, v - 0.05, 0.014), (t + h - 0.08, v, 0.022), Paint(PLASTER, 0x6d6a5c, 1.));
            }
        }
        Style::Shut => {
            for i in 0..4 {
                let v = y + 0.05 + i as f32 * (tall - 0.05) / 4.;
                let lean = 0.03 * (i % 2) as f32;
                w.slab(b, (t - h - 0.06 + lean, v, 0.05), (t + h + 0.03 + lean, v + tall / 4. - 0.05, 0.075), Paint(WOOD, pick(&[0x54432f, 0x463a2c, 0x5e4c38], i + t as i32), 1.));
            }
        }
    }
}

/// A flat that is closed: a door with everything a door has. The lamp above it says
/// whether anybody is at home.
fn door(b: &mut Builder, w: Wall, t: f32, y: f32, number: &str, lit: Option<u32>) {
    let seed = (t * 31. + y * 7. + w.at * 3.) as i32;
    let tint = pick(&[0x4a3228, 0x2f4644, 0x4c4a3e, 0x3a3444, 0x553028], seed);
    let (h, tall) = (0.46, 2.08);
    w.taken(b, (t - h - 0.4, y), (t + h + 0.4, y + tall + 0.35));
    w.slab(b, (t - h, y, 0.), (t + h, y + tall, 0.03), Paint(if chance(seed + 3) > 0.5 { PLATE } else { WOOD }, tint, 0.95));
    for (a, z) in [(0.22, 0.92), (1.08, 1.86)] {
        w.slab(b, (t - h + 0.12, y + a, 0.03), (t + h - 0.12, y + z, 0.042), Paint(PLASTER, tint, 0.8));
    }
    for s in [-1f32, 1.] {
        w.slab(b, (t + s * h, y, 0.), (t + s * (h + 0.09), y + tall + 0.09, 0.075), FRAME);
    }
    w.slab(b, (t - h, y + tall, 0.), (t + h, y + tall + 0.09, 0.075), FRAME);
    w.slab(b, (t - h - 0.08, y, 0.), (t + h + 0.08, y + 0.035, 0.1), Paint(CONCRETE, 0x55534c, 1.));
    // Handle, lock and spy hole.
    let whole = std::mem::replace(&mut b.fine, true);
    let u = t + (h - 0.09) * if chance(seed + 1) > 0.5 { 1. } else { -1. };
    w.slab(b, (u - 0.025, y + 0.92, 0.03), (u + 0.025, y + 1.14, 0.045), CHROME);
    w.rod(b, (u, y + 1.06, 0.075), (u + (t - u).signum() * 0.12, y + 1.06, 0.075), 0.011, 0x9a9c98);
    w.rod(b, (u, y + 1.06, 0.03), (u, y + 1.06, 0.08), 0.012, 0x9a9c98);
    w.rod(b, (t, y + 1.52, 0.03), (t, y + 1.52, 0.05), 0.014, 0x9a9c98);
    // The slot for letters, and what is still in it.
    w.slab(b, (t - 0.13, y + 0.98, 0.042), (t + 0.13, y + 1.03, 0.05), CHROME);
    if chance(seed + 2) > 0.6 {
        w.slab(b, (t - 0.1, y + 0.99, 0.04), (t + 0.08, y + 1.02, 0.1), Paint(PLASTER, 0x9a9484, 1.));
    }
    w.slab(b, (t - 0.17, y + 1.64, 0.042), (t + 0.17, y + 1.76, 0.05), Paint(PLATE, 0x1a1e21, 1.));
    w.paint(b, t, y + 1.735, 0.053, number, 0.011, 0xb8a878);
    // Bell and meter next to the frame.
    let v = t - (u - t).signum() * (h + 0.24);
    w.slab(b, (v - 0.045, y + 1.12, 0.), (v + 0.045, y + 1.26, 0.025), Paint(PLATE, 0x3a3f42, 1.));
    w.slab(b, (v - 0.014, y + 1.2, 0.025), (v + 0.014, y + 1.228, 0.03), Paint(GLOW, if lit.is_some() { 0x40a060 } else { 0x702018 }, 1.));
    b.fine = whole;
    if let Some(color) = lit {
        w.slab(b, (t - 0.16, y + tall + 0.16, 0.), (t + 0.16, y + tall + 0.27, 0.09), FRAME);
        w.slab(b, (t - 0.13, y + tall + 0.14, 0.015), (t + 0.13, y + tall + 0.165, 0.08), Paint(GLOW, color, 1.));
    }
}

/// A roller shutter. What it looks like is in ironwork.rs.
fn shutter(b: &mut Builder, w: Wall, span: (f32, f32), tall: f32, tint: u32) {
    raised(b, w, span, tall, 0., tint);
}
/// The same, pulled up as far as `open`.
fn raised(b: &mut Builder, w: Wall, (a, z): (f32, f32), tall: f32, open: f32, tint: u32) {
    w.taken(b, (a - 0.25, 0.), (z + 0.25, tall + 0.35));
    let seed = (a * 13. + w.at * 7.) as i32;
    ironwork::shutter(&mut w.bench(b, (a + z) * 0.5, 0.), (z - a, tall), open, tint, seed);
}

/// Cloth on two arms above a shop, sloping down from the wall. Stripes in two colours.
fn awning(b: &mut Builder, w: Wall, (a, z): (f32, f32), y: f32, deep: f32, colors: (u32, u32)) {
    let drop = deep * 0.42;
    let n = ((z - a) / 0.3).round().max(2.) as i32;
    let mid = w.at((a + z) * 0.5, y - drop * 0.5, deep * 0.5);
    let size = w.along() * (z - a) + w.out.abs() * deep + Y * (drop + 0.3);
    let slope = (w.out * drop + Y * deep).unit();
    b.round(mid, size, CARPET, |batch| {
        for i in 0..n {
            let (p, q) = (a + (z - a) * i as f32 / n as f32, a + (z - a) * (i + 1) as f32 / n as f32);
            batch.color(if i % 2 == 0 { colors.0 } else { colors.1 }, 1. + CLOTH);
            // It sags a little between the arms.
            let at = |t: f32, k: f32| w.at(t, y - drop * k - 0.05 * (k * std::f32::consts::PI).sin(), deep * k);
            for k in 0..3 {
                let (u, v) = (k as f32 / 3., (k + 1) as f32 / 3.);
                let c = [at(p, u), at(p, v), at(q, v), at(q, u)];
                for (normal, order) in [(slope, [0, 1, 2, 3]), (slope * -1., [3, 2, 1, 0])] {
                    batch.normal(normal.0, normal.1, normal.2);
                    for j in order {
                        batch.vertex(c[j] + normal * 0.004);
                    }
                }
            }
            // The fringe in front, cut into tongues.
            let c = [at(p, 1.), at(p, 1.) - Y * 0.17, at((p + q) * 0.5, 1.) - Y * 0.23, at(q, 1.) - Y * 0.17, at(q, 1.)];
            for (normal, order) in [(w.out, [0, 1, 2, 4, 2, 3, 4, 4]), (w.out * -1., [4, 2, 1, 0, 4, 4, 3, 2])] {
                batch.normal(normal.0, normal.1, normal.2);
                for j in order {
                    batch.vertex(c[j] + normal * 0.003);
                }
            }
        }
    });
    for t in [a + 0.08, z - 0.08] {
        w.rod(b, (t, y - drop - 0.03, deep - 0.03), (t, y - drop - 0.35, 0.02), 0.014, 0x5a5550);
    }
    w.rod(b, (a, y - drop - 0.02, deep), (z, y - drop - 0.02, deep), 0.016, 0x5a5550);
    w.slab(b, (a - 0.05, y - 0.06, 0.), (z + 0.05, y + 0.08, 0.1), FRAME);
}

/// A sheet of corrugated iron on brackets, instead of an awning.
fn tin(b: &mut Builder, w: Wall, (a, z): (f32, f32), y: f32, deep: f32, tint: u32) {
    let drop = 0.22 * deep;
    let mid = w.at((a + z) * 0.5, y - drop * 0.5, deep * 0.5);
    let size = w.along() * (z - a) + w.out.abs() * deep + Y * (drop + 0.1);
    let slope = (w.out * drop + Y * deep).unit();
    let n = ((z - a) / 0.09) as i32;
    b.round(mid, size, PLATE, |batch| {
        batch.color(tint, 1.);
        let wave = |i: i32| 0.016 * (i as f32 * std::f32::consts::FRAC_PI_2).sin();
        for i in 0..n {
            let (p, q) = (a + (z - a) * i as f32 / n as f32, a + (z - a) * (i + 1) as f32 / n as f32);
            let c = [w.at(p, y + wave(i), 0.), w.at(p, y - drop + wave(i), deep), w.at(q, y - drop + wave(i + 1), deep), w.at(q, y + wave(i + 1), 0.)];
            let lean = w.along() * ((wave(i) - wave(i + 1)) / ((z - a) / n as f32));
            for (normal, order) in [((slope + lean).unit(), [0, 1, 2, 3]), ((slope + lean).unit() * -1., [3, 2, 1, 0])] {
                batch.normal(normal.0, normal.1, normal.2);
                for j in order {
                    batch.vertex(c[j] + normal * 0.003);
                }
            }
        }
    });
    let m = ((z - a) / 1.6).ceil() as i32;
    for i in 0..=m {
        let t = a + 0.06 + (z - a - 0.12) * i as f32 / m as f32;
        w.rod(b, (t, y - drop - 0.02, deep - 0.05), (t, y - drop - 0.45, 0.01), 0.013, 0x4a4038);
        w.rod(b, (t, y - 0.03, 0.01), (t, y - drop - 0.03, deep - 0.03), 0.013, 0x4a4038);
    }
}

/// A rain pipe with its clamps, and the gutter it comes from.
fn drain(b: &mut Builder, w: Wall, t: f32, (y0, y1): (f32, f32), r: f32) {
    let tint = pick(&[0x4c3a30, 0x3a3f42, 0x46443c], (t * 17.) as i32);
    let d = r + 0.03;
    let n = ((y1 - y0) / 3.5).ceil() as i32;
    for i in 0..n {
        let (a, z) = (y0 + (y1 - y0) * i as f32 / n as f32, y0 + (y1 - y0) * (i + 1) as f32 / n as f32);
        w.rod(b, (t, a, d), (t, z, d), r, tint);
        w.rod(b, (t, z - 0.07, d), (t, z + 0.01, d), r * 1.25, tint);
        w.slab(b, (t - r * 1.7, (a + z) * 0.5, 0.), (t + r * 1.7, (a + z) * 0.5 + 0.04, d * 2. - 0.02), RUST);
    }
}

/// Steel tubes with wires in them along a wall, with boxes where one turns down.
fn conduit(b: &mut Builder, w: Wall, (a, z): (f32, f32), y: f32, drops: &[f32]) {
    let whole = std::mem::replace(&mut b.fine, true);
    for (k, r) in [0.022, 0.014, 0.018].into_iter().enumerate() {
        w.rod(b, (a, y + 0.07 * k as f32, 0.04), (z, y + 0.07 * k as f32, 0.04), r, [0x4a4e50, 0x5a4436, 0x3c4143][k]);
    }
    let n = ((z - a) / 1.7) as i32;
    for i in 0..=n {
        let t = a + (z - a) * i as f32 / n as f32;
        w.slab(b, (t - 0.02, y - 0.04, 0.), (t + 0.02, y + 0.18, 0.065), RUST);
    }
    for &t in drops {
        w.slab(b, (t - 0.11, y - 0.06, 0.), (t + 0.11, y + 0.2, 0.09), Paint(PLATE, 0x4b4f50, 1.));
        w.rod(b, (t, y - 0.06, 0.035), (t, y - 1.4, 0.035), 0.013, 0x4a4e50);
    }
    b.fine = whole;
}

/// A vent behind slats, with a long dirty streak below it.
fn grille(b: &mut Builder, w: Wall, t: f32, y: f32, wide: f32, tall: f32) {
    let whole = std::mem::replace(&mut b.fine, true);
    w.taken(b, (t - wide * 0.5, y), (t + wide * 0.5, y + tall));
    let (a, z) = (t - wide * 0.5, t + wide * 0.5);
    w.slab(b, (a, y, 0.), (z, y + tall, 0.012), BLACK);
    for (p, q) in [((a - 0.05, y - 0.05), (z + 0.05, y)), ((a - 0.05, y + tall), (z + 0.05, y + tall + 0.05)), ((a - 0.05, y), (a, y + tall)), ((z, y), (z + 0.05, y + tall))] {
        w.slab(b, (p.0, p.1, 0.), (q.0, q.1, 0.05), Paint(PLATE, 0x4e4c46, 1.));
    }
    let n = (tall / 0.075) as i32;
    for i in 0..n {
        let v = y + tall * (i as f32 + 0.3) / n as f32;
        w.slab(b, (a, v, 0.012), (z, v + 0.028, 0.045), Paint(PLATE, 0x46443e, 1.));
    }
    b.fine = whole;
}

/// A box of old boards with soil in it.
pub(super) fn trough(b: &mut Builder, low: V, high: V) {
    let n = 3;
    let along_x = high.0 - low.0 > high.2 - low.2;
    for i in 0..n {
        let (y0, y1) = (low.1 + (high.1 - low.1) * i as f32 / n as f32, low.1 + (high.1 - low.1) * (i as f32 + 0.94) / n as f32);
        let tint = |k: i32| Paint(WOOD, pick(&[0x4c3f31, 0x574634, 0x40362c, 0x4a4a3c], i * 3 + k + (low.0 * 3.) as i32), 1.);
        for (p, q, k) in [
            (V(low.0, y0, low.2), V(high.0, y1, low.2 + 0.05), 0), (V(low.0, y0, high.2 - 0.05), V(high.0, y1, high.2), 1),
            (V(low.0, y0, low.2 + 0.05), V(low.0 + 0.05, y1, high.2 - 0.05), 2), (V(high.0 - 0.05, y0, low.2 + 0.05), V(high.0, y1, high.2 - 0.05), 3),
        ] {
            b.slab(p, q, tint(k));
        }
    }
    b.slab(low + V(0.05, 0., 0.05), high - V(0.05, 0.08, 0.05), Paint(CARPET, 0x2a1f17, EARTH));
    // Posts outside the boards.
    let long = if along_x { high.0 - low.0 } else { high.2 - low.2 };
    let m = (long / 1.1).ceil() as i32;
    for i in 0..=m {
        let t = (long - 0.08) * i as f32 / m as f32;
        for s in [0, 1] {
            let p = if along_x { V(low.0 + t, low.1, [low.2 - 0.03, high.2][s]) } else { V([low.0 - 0.03, high.0][s], low.1, low.2 + t) };
            b.slab(p, p + if along_x { V(0.08, high.1 - low.1 + 0.03, 0.03) } else { V(0.03, high.1 - low.1 + 0.03, 0.08) }, Paint(WOOD, 0x352c24, 1.));
        }
    }
}

/// The steel edge of a floor, with rust below it.
fn band(b: &mut Builder, w: Wall, (a, z): (f32, f32), y: f32) {
    w.slab(b, (a, y - 0.3, 0.), (z, y - 0.26, 0.09), RUST);
    w.slab(b, (a, y - 0.04, 0.), (z, y, 0.09), RUST);
    w.slab(b, (a, y - 0.26, 0.), (z, y - 0.04, 0.03), Paint(PLATE, 0x3d3a36, 1.));
}

/// Electricity meters, a fuse box and their pipes.
fn meters(b: &mut Builder, w: Wall, t: f32, y: f32, n: i32) {
    let whole = std::mem::replace(&mut b.fine, true);
    w.taken(b, (t - n as f32 * 0.17, y), (t + n as f32 * 0.17, y + 0.8));
    for i in 0..n {
        let u = t + (i as f32 - (n - 1) as f32 * 0.5) * 0.3;
        w.slab(b, (u - 0.12, y, 0.), (u + 0.12, y + 0.34, 0.13), Paint(PLATE, pick(&[0x565b58, 0x4b4f52, 0x5e5a4e], i), 1.));
        w.slab(b, (u - 0.08, y + 0.17, 0.13), (u + 0.08, y + 0.29, 0.135), Paint(PLATE, 0x0d1213, 0.35));
        w.slab(b, (u - 0.05, y + 0.07, 0.13), (u - 0.03, y + 0.09, 0.135), Paint(GLOW, pick(&[0x40a060, 0xb03020, 0x40a060], i * 7 + t as i32), 1.));
        w.rod(b, (u, y + 0.34, 0.06), (u, y + 0.75, 0.06), 0.016, 0x4a4a46);
    }
    let h = n as f32 * 0.15 + 0.05;
    w.rod(b, (t - h, y + 0.76, 0.06), (t + h, y + 0.76, 0.06), 0.024, 0x4a4a46);
    b.fine = whole;
}

/// A cable that hangs in a curve, `sag` metres lower in the middle.
fn cable(b: &mut Builder, a: V, z: V, sag: f32, r: f32) {
    let at = |t: f32| a + (z - a) * t - Y * (sag * 4. * t * (1. - t));
    let n = 7;
    for i in 0..n {
        let (from, to) = (at(i as f32 / n as f32), at((i + 1) as f32 / n as f32));
        rod(b, from, to, r, PLATE, 0x15181c);
        // In low quality it would fall apart into dashes from across the lane.
        farlines::add(b, from, to, r, PLATE, 0x15181c);
    }
}
/// Bulbs on a cable.
fn fairy(b: &mut Builder, a: V, z: V, sag: f32, n: i32) {
    cable(b, a, z, sag, 0.007);
    for i in 1..n {
        let t = i as f32 / n as f32;
        let p = a + (z - a) * t - Y * (sag * 4. * t * (1. - t) + 0.045);
        b.brick(p, V(0.032, 0.05, 0.032), Paint(GLOW, pick(&[0xe8a050, 0xd86a40, 0xe0b870, 0x57483a], i * 3 + n), 1.));
    }
}

/// A paper lantern. `p` is its middle. Dark ones have lost their bulb.
fn lantern(b: &mut Builder, p: V, r: f32, color: Option<u32>, cord: f32) {
    let tall = r * 1.15;
    let skin = if color.is_some() { GLOW } else { PLASTER };
    b.round(p, V(r * 2., tall * 2., r * 2.), skin, |batch| {
        const RIBS: i32 = 7;
        // Height, radius, and brightness: paper glows around the bulb, wire does not.
        let ring = |k: i32, wire: bool| {
            let v = (k as f32 + if wire { 0.12 } else { 0. }) / RIBS as f32 * 2. - 1.;
            (v * tall, r * (1. - v.abs().powf(2.6) * 0.62) * if wire { 1. } else { 0.985 }, 0.4 + 0.6 * (1. - v * v))
        };
        let tint = |f: f32| match color {
            Some(c) => [16, 8, 0].iter().map(|s| ((((c >> s) & 255) as f32 * f) as u32) << s).sum(),
            None => 0x5a3028,
        };
        for k in 0..RIBS {
            for (low, high, dim) in [(ring(k, false), ring(k, true), 0.72), (ring(k, true), ring(k + 1, false), 1.)] {
                for i in 0..11 {
                    let turn = |i: i32| (i as f32 / 11. * std::f32::consts::TAU).sin_cos();
                    let ((s0, c0), (s1, c1)) = (turn(i), turn(i + 1));
                    for (s, c, (y, r, f)) in [(s0, c0, low), (s0, c0, high), (s1, c1, high), (s1, c1, low)] {
                        batch.color(tint(f * dim), 1.);
                        batch.normal(s, 0., c);
                        batch.vertex(p + V(s * r, y, c * r));
                    }
                }
            }
        }
    });
    for y in [-tall, tall] {
        rod(b, p + Y * (y - 0.02), p + Y * (y + 0.02), r * 0.42, PLATE, 0x1c1a18);
    }
    if cord > 0. {
        rod(b, p + Y * tall, p + Y * (tall + cord), 0.006, PLATE, 0x15181c);
    }
    rod(b, p - Y * (tall + 0.16), p - Y * tall, 0.012, CARPET, 0x7a2a22);
}

/// A sign with its back to a wall.
#[allow(clippy::too_many_arguments)]
fn sign(b: &mut Builder, w: Wall, name: &str, t: f32, y: f32, tall: f32, colors: (u32, u32), board: Option<u32>) {
    let shape = neon::find(name);
    let wide = shape.map_or(name.len() as f32 * 0.8, |s| s.wide / s.tall) * tall;
    let mut d = 0.02;
    if let Some(tint) = board {
        w.slab(b, (t - wide * 0.5 - 0.12, y - tall * 0.5 - 0.1, 0.), (t + wide * 0.5 + 0.12, y + tall * 0.5 + 0.1, 0.07), Paint(PLATE, tint, 1.));
        d = 0.08;
    }
    if shape.is_some() {
        b.neon(name, w.at(t, y, d), w.right(), tall, colors);
    } else {
        w.text(b, t, y + tall * 0.5, d, name, tall / 7., colors.0);
    }
}

/// A sign that sticks out over the street, readable from both sides.
fn blade(b: &mut Builder, w: Wall, name: &str, t: f32, y: f32, tall: f32, gap: f32, colors: (u32, u32)) {
    let Some(shape) = neon::find(name) else { return };
    let wide = shape.wide / shape.tall * tall;
    let mid = w.at(t, y, gap + wide * 0.5 + 0.06);
    let across = w.along();
    let size = w.out.abs() * (wide + 0.12) + Y * (tall + 0.14) + across * 0.13;
    b.brick(mid, size, Paint(PLATE, 0x191d20, 1.));
    for s in [-1f32, 1.] {
        let out = across * s;
        b.neon(name, mid + out * 0.07, V(out.2, 0., -out.0), tall, colors);
        w.rod(b, (t, y + s * tall * 0.36, 0.), (t, y + s * tall * 0.36, gap + 0.02), 0.022, 0x3a3d40);
    }
}

/// Plants in whatever holds earth, on a ledge or behind a railing.
fn pots(b: &mut Builder, a: V, z: V, seed: i32) {
    let whole = std::mem::replace(&mut b.fine, true);
    let n = ((z - a).len() / 0.34).max(1.) as i32;
    let along = (z - a).unit();
    for i in 0..n {
        let r = |k: i32| chance(seed * 7 + i * 13 + k);
        if r(0) < 0.18 {
            continue;
        }
        let p = a + (z - a) * ((i as f32 + 0.5) / n as f32) + along * (0.06 * (r(1) - 0.5));
        let (wide, tall) = (0.09 + 0.05 * r(2), 0.14 + 0.1 * r(3));
        let pot = pick(&[0x6a3f2c, 0x4a4e50, 0x6a644c, 0x35484c], seed + i * 5);
        b.round(p + Y * (tall * 0.5), V(wide * 2., tall, wide * 2.), PLASTER, |batch| tube(batch, p, p + Y * tall, wide * 0.72, wide, pot, 9));
        let high = 0.18 + 0.4 * r(4);
        let green = pick(&[0x35502a, 0x43582c, 0x2c4a34, 0x5a5a2c], seed + i * 3);
        b.round(p + Y * (tall + high * 0.5), V(0.4, high, 0.4), LEAF, |batch| {
            batch.color(green, 1.);
            for k in 0..12 {
                // Long leaves that lean outwards.
                let (s, c) = (k as f32 * 2.399 + r(5) * 6.).sin_cos();
                let lean = 0.35 + 0.65 * r(6 + k);
                let foot = p + Y * (tall - 0.02);
                let tip = foot + V(s, 0., c) * (0.2 * lean) + Y * (high * (1.15 - lean * 0.6));
                let side = V(c, 0., -s) * (0.018 + 0.02 * r(20 + k));
                let mid = (foot + tip) * 0.5 + Y * (0.06 * high) + V(s, 0., c) * 0.02;
                let n = (V(s, 0., c) * 0.7 + Y * 0.7).unit();
                batch.normal(n.0, n.1, n.2);
                for v in [foot - side * 0.4, foot + side * 0.4, mid + side, mid - side, mid - side, mid + side, tip, tip] {
                    batch.vertex(v);
                }
            }
        });
    }
    b.fine = whole;
}

/// Bricks showing where the render came off. The edge follows the courses, and each patch
/// lies a little deeper than the crumbling rim around it.
fn bare(b: &mut Builder, w: Wall, t: f32, y: f32, size: f32, seed: i32) {
    let whole = std::mem::replace(&mut b.fine, true);
    let rows = ((size * 0.75 / 0.16) as i32).max(3);
    let (mut a, mut z) = (t - size * 0.12, t + size * 0.12);
    for i in 0..rows {
        let r = |k: i32| chance(seed * 11 + i * 5 + k);
        // Wide in the middle, ragged everywhere.
        let v = (i as f32 + 0.5) / rows as f32 * 2. - 1.;
        let half = size * 0.5 * (1. - v * v).sqrt();
        a = a * 0.35 + (t - half * (0.55 + 0.6 * r(0))) * 0.65;
        z = z * 0.35 + (t + half * (0.55 + 0.6 * r(1))) * 0.65;
        let h = y - size * 0.375 + 0.16 * i as f32;
        let rim = Paint(PLASTER, 0x6d675a, 1.);
        w.slab(b, (a - 0.035, h - 0.012, 0.), (z + 0.03, h + 0.172, 0.0025), rim);
        w.slab(b, (a, h, 0.), (z, h + 0.16, 0.005), Paint(BRICK, 0x4f3c33, 1.));
    }
    b.fine = whole;
}

/// Handrails, posts and side beams for a straight flight between two points on its
/// middle line.
fn flight(b: &mut Builder, foot: V, head: V, wide: f32, rails: [bool; 2]) {
    let along = (head - foot).flat().unit();
    let side = V(-along.2, 0., along.0);
    for (s, rail) in [-1f32, 1.].into_iter().zip(rails) {
        let (a, z) = (foot + side * (s * wide * 0.5), head + side * (s * wide * 0.5));
        rod(b, a - Y * 0.08, z - Y * 0.1, 0.055, PLATE, 0x353a3d);
        if !rail {
            continue;
        }
        for (h, r, tint) in [(1.02, 0.024, 0x5f5a52), (0.55, 0.011, 0x454a4c)] {
            rod(b, a + Y * h, z + Y * h, r, PLATE, tint);
        }
        for k in 0..=6 {
            let p = a + (z - a) * (k as f32 / 6.);
            rod(b, p - Y * 0.05, p + Y * 1.02, 0.017, PLATE, 0x454a4c);
        }
    }
}

// ---------------------------------------------------------------------------
// Everything in its place
// ---------------------------------------------------------------------------

pub(super) fn build(b: &mut Builder) {
    ground_fronts(b);
    upper_fronts(b);
    towers(b);
    lanes(b);
    roofs(b);
    ways(b);
    for (a, z) in eastside::LINES {
        rod(b, a, z, 0.005, PLATE, 0x8a8a84);
    }
    for (fit, low, high) in FITTED {
        // What stands in a room is drawn from nearby only. Tanks on roofs are seen from far.
        b.fine = ROOMS.iter().any(|r| r.holds((low + high) * 0.5));
        furniture(b, fit, low, high);
    }
    b.fine = true;
    capsules(b);
    rooms(b);
    b.fine = false;
}

fn ground_fronts(b: &mut Builder) {
    // --- Long Night Noodles, to the street ---
    let w = west(6.5);
    let dado = Paint(TILES, 0x3d5048, 0.8);
    for (a, z) in [(11., 12.15), (13.85, 15.35), (16.75, 17.)] {
        w.slab(b, (a, 0., 0.), (z, 1.05, 0.02), dado);
        w.slab(b, (a, 1.05, 0.), (z, 1.1, 0.04), Paint(WOOD, 0x4a3324, 0.8));
    }
    w.slab(b, (15.35, 0., 0.), (16.75, 0.95, 0.02), dado);
    frame(b, w, 13., 0., 1.5, 2.5, Paint(WOOD, 0x4a3324, 0.8));
    frame(b, w, 16.05, 1.05, 1.2, 1.35, Paint(WOOD, 0x4a3324, 0.8));
    // The shelf in front of the hatch, with sauces.
    w.slab(b, (15.3, 0.98, -0.25), (16.8, 1.04, 0.34), Paint(WOOD, 0x5e4430, 0.6));
    awning(b, w, (15.15, 16.98), 2.95, 1.1, (0x7a2c24, 0x8a8068));
    tin(b, w, (11.9, 14.1), 2.95, 1.0, 0x5a4436);
    sign(b, w, "NOODLES", 14.0, 3.42, 0.62, (WARM, RED), Some(0x1c1916));
    drain(b, w, 11.25, (0.1, 3.6), 0.05);
    // To the lane: the side door, a window of the diner, pipes.
    let w = north(11.);
    frame(b, w, 10., 0., 1.5, 2.5, FRAME);
    window(b, w, 7.7, 1.2, 1.3, 1., 0xffa850, Style::Bars);
    window(b, w, 12.2, 1.4, 0.9, 0.8, 0xc07a38, Style::Blind);
    w.slab(b, (6.5, 0., 0.), (9.15, 0.5, 0.03), Paint(CONCRETE, 0x45443f, 1.));
    w.slab(b, (10.85, 0., 0.), (13.5, 0.5, 0.03), Paint(CONCRETE, 0x45443f, 1.));
    bare(b, w, 11.5, 2.2, 1.1, 3);
    // To the start, below the stairs.
    let w = south(17.);
    window(b, w, 11.4, 1.5, 1.2, 1., 0xffa850, Style::Blind);
    w.slab(b, (6.5, 0., 0.), (20., 0.55, 0.03), Paint(CONCRETE, 0x45443f, 1.));
    shutter(b, w, (15., 17.4), 2.5, 0x4a4038);
    door(b, w, 18.7, 0.03, "1B", None);
    meters(b, w, 14.1, 1.3, 3);
    bare(b, w, 13.2, 2.8, 1.3, 8);
    // The back door to the market, and the exhaust of the kitchen.
    let w = east(20.);
    frame(b, w, 15., 0., 1.5, 2.5, FRAME);
    tin(b, w, (14.0, 16.0), 3., 1., 0x4a4a42);
    sign(b, w, "RAMEN", 16.45, 2.4, 1.5, (RED, WARM), Some(0x1c1916));
    w.slab(b, (13.4, 0., 0.), (14.15, 0.55, 0.03), Paint(CONCRETE, 0x45443f, 1.));
    w.slab(b, (15.85, 0., 0.), (17., 0.55, 0.03), Paint(CONCRETE, 0x45443f, 1.));
    let w = north(13.4);
    window(b, w, 14.6, 1.6, 0.9, 0.8, 0xe8d8a0, Style::Bars);
    for (x, y) in [(18.2, 2.5), (19.1, 2.5)] {
        w.slab(b, (x - 0.34, y - 0.3, 0.), (x + 0.34, y + 0.3, 0.1), Paint(PLATE, 0x4d4a44, 1.));
        for k in 0..6 {
            w.slab(b, (x - 0.3, y - 0.24 + k as f32 * 0.085, 0.1), (x + 0.3, y - 0.2 + k as f32 * 0.085, 0.13), Paint(PLATE, 0x5e5a50, 1.));
        }
    }

    // --- The arcade ---
    for w in [west(7.6), east(20.)] {
        // The gate that nobody pulls down any more, rolled up in its box.
        w.slab(b, (3., 3.05, 0.), (6.2, 3.65, 0.3), Paint(PLATE, 0x33383a, 1.));
        for t in [2.92, 6.2] {
            w.slab(b, (t, 0., 0.), (t + 0.08, 3.05, 0.12), FRAME);
        }
    }
    sign(b, west(7.29), "24H", 4.6, 3.35, 0.46, (CYAN, GREEN), None);
    sign(b, east(20.31), "OPEN", 5.4, 3.35, 0.34, (GREEN, CYAN), None);
    // Shops on the south side of it, and closed ones on the north side.
    let w = north(6.2);
    shutter(b, w, (7.78, 8.85), 2.5, 0x3f4a4c);
    raised(b, w, (11.6, 13.2), 2.5, eastside::STUCK, 0x4c3f36);
    shutter(b, w, (13.45, 15.05), 2.5, 0x3b444a);
    door(b, w, 18.3, 0.015, "A4", Some(0xffb060));
    window(b, w, 19.3, 1.1, 0.9, 1.1, 0x0, Style::Shut);
    for (t, name, c) in [(12.4, "STALL PARTS", (CYAN, WARM)), (14.25, "STALL BOOKS", (WARM, CYAN)), (8.3, "STALL TEA", (GREEN, WARM))] {
        sign(b, w, name, t, 3.12, 0.34, c, Some(0x15181a));
    }
    let w = south(3.);
    raised(b, w, (15.9, 17.7), 2.5, 2.36, 0x44403a);
    backstreet::repairs(b);
    door(b, w, 18.8, 0.015, "A7", None);
    sign(b, w, "STALL REPAIR", 16.8, 3.12, 0.34, (CYAN, WARM), Some(0x15181a));
    // The pawnbroker, to both sides.
    frame(b, w, 13., 0., 1.5, 2.5, Paint(WOOD, 0x3d2a20, 0.8));
    frame(b, w, 10.2, 0.8, 2.4, 1.6, Paint(WOOD, 0x3d2a20, 0.8));
    sign(b, w, "PAWN YOUR PAST", 11.4, 2.95, 0.34, (GREEN, CYAN), Some(0x101416));
    let w = west(7.6);
    frame(b, w, 0.8, 0.8, 2.6, 1.6, Paint(WOOD, 0x3d2a20, 0.8));
    w.slab(b, (-1.4, 0., 0.), (3., 0.72, 0.03), Paint(TILES, 0x37463f, 0.8));
    awning(b, w, (-0.7, 2.3), 3.1, 0.9, (0x2c4a44, 0x7c7a68));
    // Its bars are down on the outside, wide enough apart to look at the goods.
    for i in 0..9 {
        let t = -0.4 + 2.4 * i as f32 / 8.;
        w.rod(b, (t, 0.8, 0.05), (t, 2.4, 0.05), 0.01, 0x4a453e);
    }
    let w = north(-1.4);
    frame(b, w, 11., 0., 1.5, 2.4, FRAME);
    window(b, w, 8.8, 1.7, 1., 0.7, 0x9a6a3c, Style::Bars);
    meters(b, w, 13.4, 1.2, 4);
    drain(b, w, 14.6, (0.1, 11.8), 0.06);
    conduit(b, w, (8.2, 19.8), 3.2, &[10.2, 13.4, 17.9]);
    grille(b, w, 19., 2.1, 0.9, 0.6);
    bare(b, w, 9.4, 1.1, 1.3, 61);
    bare(b, w, 18.6, 1.2, 1.5, 63);
    drain(b, w, 7.95, (0.1, 3.6), 0.05);
    w.slab(b, (7.6, 0., 0.), (10.15, 0.5, 0.03), Paint(CONCRETE, 0x45443f, 1.));
    w.slab(b, (11.85, 0., 0.), (20., 0.5, 0.03), Paint(CONCRETE, 0x45443f, 1.));
    // To the lane on the south side: nobody looks at this wall, so everything is on it.
    let w = south(8.);
    w.slab(b, (7.6, 0., 0.), (20., 0.5, 0.03), Paint(CONCRETE, 0x45443f, 1.));
    window(b, w, 8.6, 1.5, 1., 0.9, 0x7fb8c0, Style::Bars);
    window(b, w, 16.4, 1.7, 1.1, 0.7, 0xc98a4a, Style::Bars);
    door(b, w, 13.4, 0.03, "A2", Some(0xd8c090));
    meters(b, w, 11.2, 1.25, 5);
    drain(b, w, 9.6, (0.1, 7.6), 0.07);
    drain(b, w, 18.4, (0.1, 3.6), 0.05);
    bare(b, w, 15.1, 2.4, 1.2, 21);
    conduit(b, w, (7.8, 19.8), 3.25, &[11.2, 14.6]);
    grille(b, w, 19.2, 2.3, 0.8, 0.5);
    // To the market.
    let w = east(20.);
    shutter(b, w, (-0.9, 1.9), 2.6, 0x4a3d34);
    sign(b, w, "STALL LUCK", 0.5, 3.2, 0.4, (GREEN, RED), Some(0x15181a));
    window(b, w, 7.2, 1.1, 1., 1.2, 0xb87a48, Style::Curtain);

    // --- The clinic, to the street and to the lane ---
    let w = west(7.);
    frame(b, w, -9., 0., 1.5, 2.5, CHROME);
    frame(b, w, -6.2, 0.9, 2.6, 1.5, CHROME);
    w.slab(b, (-8.15, 0., 0.), (-4., 0.82, 0.025), Paint(TILES, 0x5a7476, 0.7));
    w.slab(b, (-10.6, 0., 0.), (-9.85, 0.82, 0.025), Paint(TILES, 0x5a7476, 0.7));
    sign(b, w, "AXON", -7.75, 2.2, 1.5, (CYAN, GREEN), Some(0x121718));
    w.slab(b, (-9.9, 2.75, 0.), (-8.1, 3.25, 0.12), Paint(PLATE, 0x1a2224, 1.));
    w.text(b, -9., 3.12, 0.125, "NEW ARMS OLD PRICES", 0.0145, 0x7fe0d0);
    drain(b, w, -10.3, (0.1, 3.6), 0.05);
    let w = south(-4.);
    frame(b, w, 12., 0., 1.5, 2.4, FRAME);
    window(b, w, 9., 1.3, 1.5, 1., 0x7fc8c8, Style::Blind);
    door(b, w, 17.6, 0.03, "D3", Some(0xffb060));
    meters(b, w, 18.8, 1.3, 2);
    // Painted by hand, a long time ago, for whoever comes from the market.
    w.slab(b, (13.05, 0.95, 0.), (16.35, 2.75, 0.006), Paint(PLASTER, 0x6f7a70, 1.));
    w.slab(b, (13.05, 2.55, 0.006), (16.35, 2.75, 0.008), Paint(PLASTER, 0x7a3a30, 1.));
    w.paint(b, 14.7, 2.44, 0.009, "TIRED HANDS?", 0.036, 0x2a2c28);
    w.paint(b, 14.7, 2.02, 0.009, "HAVE OURS", 0.05, 0x7a3a30);
    w.paint(b, 14.7, 1.4, 0.009, "FROM 90 A WEEK", 0.024, 0x2a2c28);
    conduit(b, w, (7.3, 19.8), 3.3, &[9., 13.6, 18.8]);
    grille(b, w, 13.5, 2.95, 0.7, 0.35);
    drain(b, w, 16.65, (0.1, 3.6), 0.05);
    bare(b, w, 8., 2.2, 1.2, 67);
    w.slab(b, (7., 0., 0.), (11.15, 0.5, 0.03), Paint(CONCRETE, 0x45443f, 1.));
    w.slab(b, (12.85, 0., 0.), (14.4, 0.5, 0.03), Paint(CONCRETE, 0x45443f, 1.));
    w.slab(b, (15.6, 0., 0.), (20., 0.5, 0.03), Paint(CONCRETE, 0x45443f, 1.));
    bare(b, w, 10.6, 2.6, 0.9, 31);
    bare(b, w, 16.4, 2.6, 1.2, 35);
    let w = east(20.);
    shutter(b, w, (-7.2, -4.6), 2.6, 0x37444a);
    door(b, w, -8.6, 0.03, "D1", None);
    sign(b, w, "STALL MEMORY", -5.9, 3.2, 0.4, (CYAN, RED), Some(0x15181a));

    // --- House E: the passage, and shut shops towards the forecourt ---
    let w = north(-10.6);
    door(b, w, 9.6, 0.015, "D6", None);
    window(b, w, 12.6, 1.5, 1.2, 0.8, 0x8a6a3c, Style::Bars);
    meters(b, w, 16., 1.2, 6);
    door(b, w, 18.6, 0.015, "D7", Some(0xffb060));
    let w = south(-12.6);
    shutter(b, w, (10., 12.4), 2.4, 0x40403c);
    door(b, w, 14.6, 0.015, "E2", Some(0xffb060));
    window(b, w, 17., 1.2, 1.2, 1., 0x0, Style::Shut);
    let w = west(8.1);
    shutter(b, w, (-15.8, -13.6), 2.6, 0x4a3a34);
    w.slab(b, (-17., 0., 0.), (-15.9, 0.5, 0.03), Paint(CONCRETE, 0x45443f, 1.));
    let w = north(-17.);
    shutter(b, w, (15.6, 18.), 2.6, 0x3a4648);
    window(b, w, 9.4, 1.2, 1.1, 1.1, 0x0, Style::Shut);
    door(b, w, 19.1, 0.03, "E1", Some(0xffb060));
    drain(b, w, 15.2, (0.1, 3.6), 0.06);
    let w = east(20.);
    shutter(b, w, (-16.4, -14.), 2.6, 0x4c4a42);
    drain(b, w, -12.9, (0.1, 3.6), 0.06);
}

fn upper_fronts(b: &mut Builder) {
    // Steel edges of the first floor all around.
    for (w, a, z) in [
        (west(6.5), 11., 17.), (west(6.5), -1.4, 8.), (west(6.5), -10.6, -4.), (south(17.), 6.5, 20.), (north(11.), 6.5, 13.5),
        (north(13.4), 13.5, 20.), (south(8.), 6.5, 20.), (north(-1.4), 6.5, 20.), (south(-4.), 6.5, 14.4), (south(-4.), 15.6, 20.),
        (north(-17.), 5.5, 20.), (east(20.), 13.4, 17.), (east(20.), -1.4, 8.), (east(20.), -17., -4.),
    ] {
        band(b, w, (a, z), UP);
    }
    // --- The cook's flat ---
    let w = west(13.5);
    frame(b, w, 14.6, UP, 1.6, 2.5, RUST);
    window(b, w, 16.4, UP + 1.1, 0.7, 1., 0xc98a4a, Style::Curtain);
    let w = south(17.);
    window(b, w, 15.4, UP + 1., 1.3, 1.2, 0xe09a50, Style::Curtain);
    window(b, w, 18.4, UP + 1., 1.3, 1.2, 0x9a6a3c, Style::Blind);
    let w = north(13.4);
    frame(b, w, 19., UP, 1.6, 2.5, RUST);
    frame(b, w, 15.4, UP + 0.9, 1.6, 1.4, RUST);
    let w = east(20.);
    frame(b, w, 15.2, UP + 0.8, 1.8, 1.5, RUST);
    pots(b, w.at(14.4, UP + 0.8, 0.1), w.at(16., UP + 0.8, 0.1), 4);
    w.slab(b, (14.25, UP + 0.66, 0.), (16.15, UP + 0.8, 0.24), RUST);

    // --- Flats of house B, along the gallery ---
    let w = west(GALLERY[1]);
    door(b, w, 7.1, UP, "B1", Some(0xffb060));
    window(b, w, 5.8, UP + 1., 1., 1.2, 0xd89048, Style::Curtain);
    // The hallway and its doors.
    w.slab(b, (2.9, UP + 2.75, 0.), (4.9, UP + 3.2, 0.1), Paint(PLATE, 0x1a1e20, 1.));
    w.text(b, 3.9, UP + 3.1, 0.105, "FLATS B - THROUGH TO MARKET", 0.0105, 0xd8c890);
    let w = north(4.9);
    for (t, n, lit) in [(10., "B2", Some(0xffb060)), (12.6, "B3", None), (15.2, "B4", Some(0xd8d0b0)), (17.4, "B5", Some(0xffb060))] {
        door(b, w, t, UP, n, lit);
    }
    window(b, w, 11.4, UP + 1.1, 0.9, 1., 0x0, Style::Shut);
    meters(b, w, 14., UP + 1.3, 3);
    let w = south(2.9);
    frame(b, w, 14., UP, 1.5, 2.5, CHROME);
    door(b, w, 16.6, UP, "C9", None);
    // --- The capsule hotel ---
    let w = west(GALLERY[1]);
    frame(b, w, 1.7, UP, 1.5, 2.5, CHROME);
    blade(b, w, "HOTEL", -0.5, UP + 2., 2., 0.12, (CYAN, GREEN));
    w.slab(b, (0.95, UP + 2.72, 0.), (2.45, UP + 3.12, 0.08), Paint(PLATE, 0x14191c, 1.));
    w.text(b, 1.7, UP + 3.02, 0.085, "SLEEP 8C THE HOUR", 0.0125, 0x8fe8f0);
    let w = north(-1.4);
    frame(b, w, 14.6, UP + 0.9, 1., 1.4, CHROME);
    window(b, w, 10., UP + 1.9, 0.7, 0.7, 0x6aa0a8, Style::Plain);
    window(b, w, 12.2, UP + 1.9, 0.7, 0.7, 0x0, Style::Plain);
    window(b, w, 17., UP + 1., 1.2, 1.2, 0xc98a4a, Style::Bars);
    // --- Along the market, one floor up ---
    let w = east(BALCONY[0]);
    door(b, w, 7.2, UP, "B7", Some(0xffb060));
    window(b, w, 5.8, UP + 1., 1.2, 1.2, 0xe0a058, Style::Curtain);
    door(b, w, 2., UP, "C7", None);
    window(b, w, 0.4, UP + 1., 1.4, 1.2, 0x7fb0b8, Style::Blind);
    door(b, w, -5., UP, "D7", Some(0xffb060));
    window(b, w, -6.6, UP + 1., 1.2, 1.2, 0x0, Style::Shut);
    window(b, w, -8.6, UP + 1., 1.4, 1.2, 0xd08a48, Style::Curtain);
    // --- Flats of house D and E along the gallery ---
    let w = west(GALLERY[1]);
    window(b, w, -5., UP + 1., 1.2, 1.2, 0xd8a058, Style::Curtain);
    door(b, w, -6.4, UP, "D4", Some(0xffb060));
    window(b, w, -7.7, UP + 1., 1.1, 1.2, 0x0, Style::Bars);
    door(b, w, -9.3, UP, "D5", None);
    door(b, w, -13.6, UP, "E4", Some(0xd8d0b0));
    window(b, w, -15.3, UP + 1., 1.4, 1.2, 0xb87a48, Style::Blind);
    let w = north(-10.6);
    window(b, w, 10., UP + 1.1, 1.2, 1.1, 0x8a6a3c, Style::Bars);
    door(b, w, 12.2, UP, "D8", None);
    let w = south(-12.6);
    door(b, w, 9.6, UP, "E5", None);
    window(b, w, 11.4, UP + 1., 1.2, 1.2, 0xc98a4a, Style::Curtain);
    let w = east(13.5);
    window(b, w, -14.4, UP + 1., 1.4, 1.2, 0xd8a058, Style::Curtain);
    door(b, w, -16., UP, "E6", Some(0xffb060));
    let w = north(-17.);
    window(b, w, 10.4, UP + 1., 1.3, 1.2, 0x8fb0a0, Style::Curtain);
    window(b, w, 12.4, UP + 1., 1.1, 1.2, 0x0, Style::Plain);
    let w = south(-4.);
    for (t, c, s) in [(9.6, 0xc98a4a, Style::Curtain), (12.2, 0x0, Style::Shut), (17., 0x9a6a3c, Style::Bars)] {
        window(b, w, t, UP + 1., 1.2, 1.2, c, s);
    }
    let w = south(8.);
    for (t, c, s) in [(9.8, 0xd89048, Style::Curtain), (12.2, 0x0, Style::Plain), (14.4, 0x8fb0b8, Style::Blind), (16.8, 0xc98a4a, Style::Bars)] {
        window(b, w, t, UP + 1., 1.2, 1.25, c, s);
    }
    bare(b, w, 13.3, UP + 2.9, 1.4, 44);
    bare(b, w, 11., UP + 0.7, 1.1, 48);
}

/// The storeys that nobody can enter: C from 8 m, D and E from 8 m to their roofs.
fn towers(b: &mut Builder) {
    let mut wall = |w: Wall, (a, z): (f32, f32), (from, to): (i32, i32), bays: i32, seed: i32, skip: Option<f32>| {
        for j in from..to {
            let y = j as f32 * 4.;
            band(b, w, (a, z), y + 4.);
            for i in 0..bays {
                let t = a + (z - a) * (i as f32 + 0.5) / bays as f32;
                if skip.is_some_and(|s| (s - t).abs() < 1.1) {
                    continue;
                }
                let r = |k: i32| chance(seed * 101 + j * 17 + i * 5 + k);
                if r(9) < 0.14 {
                    // Only pipes and a vent here.
                    drain(b, w, t, (y + 0.1, y + 3.6), 0.05);
                    continue;
                }
                let light = if r(0) < 0.42 { 0 } else { pick(&[0xd89048, 0xe0a860, 0x8fb8c0, 0xc06a4a, 0xb8c0a0], seed + j * 3 + i) };
                let style = pick(&[Style::Curtain, Style::Blind, Style::Bars, Style::Plain, Style::Curtain, Style::Shut], seed * 3 + j * 7 + i);
                window(b, w, t, y + 1.05, 1.25, 1.3, if style == Style::Shut { 0 } else { light }, style);
                if r(4) > 0.6 {
                    // A box below the window, on brackets, with its drain.
                    w.slab(b, (t - 0.42, y + 0.2, 0.05), (t + 0.42, y + 0.78, 0.37), Paint(PLATE, 0x62655f, 1.));
                    w.slab(b, (t - 0.34, y + 0.26, 0.37), (t + 0.12, y + 0.72, 0.38), BLACK);
                    w.rod(b, (t + 0.36, y + 0.2, 0.1), (t + 0.36, y - 0.6, 0.06), 0.012, 0x6a6a60);
                }
            }
        }
    };
    wall(west(6.9), (-1.4, 3.2), (2, 3), 2, 5, None);
    wall(south(3.2), (6.9, 18.3), (2, 3), 5, 6, None);
    wall(north(-1.4), (6.9, 18.3), (2, 3), 5, 7, None);
    wall(east(18.3), (-1.4, 3.2), (2, 3), 2, 8, None);
    wall(south(-4.), (12., 18.3), (2, 4), 3, 9, Some(15.));
    wall(west(12.), (-10.6, -4.), (2, 4), 3, 10, None);
    wall(east(18.3), (-10.6, -4.), (2, 4), 3, 11, None);
    wall(north(-10.6), (13.5, 18.3), (2, 4), 2, 12, None);
    wall(west(6.5), (-17., -10.6), (2, 5), 2, 13, None);
    wall(south(-10.6), (6.5, 12.), (2, 4), 2, 14, None);
    wall(south(-10.6), (6.5, 13.5), (4, 5), 3, 15, None);
    wall(east(13.5), (-17., -10.6), (2, 4), 2, 16, None);
    wall(east(13.5), (-17., -10.6), (4, 5), 2, 17, None);
    wall(north(-17.), (6.5, 13.5), (2, 5), 3, 18, None);
    // Rain pipes from top to bottom at the corners.
    for (w, t, y) in [(south(-4.), 12.3, (4.1, 15.7)), (east(18.3), -4.3, (8.1, 15.7)), (west(6.5), -10.9, (8.1, 19.7)), (north(-17.), 13.2, (4.1, 19.7)), (south(3.2), 7.2, (8.1, 11.7))] {
        drain(b, w, t, y, 0.07);
    }
    // Columns of light on the sides that face the street and the market.
    blade(b, west(6.9), "PAWN", -1.1, 9.9, 2.6, 0.15, (GREEN, CYAN));
    blade(b, west(6.5), "CLINIC", -10.9, 9.8, 2.8, 0.15, (CYAN, GREEN));
    blade(b, east(18.3), "ZERO-K", 3.0, 10., 2.4, 1.85, (CYAN, GREEN));
    blade(b, east(18.3), "KOMA", -10.3, 11., 2.6, 0.2, (GREEN, WARM));
}

/// What hangs between the houses.
fn lanes(b: &mut Builder) {
    // Fish Lane: cables, a string of bulbs, lanterns by the side door.
    for (a, z, sag, r) in [
        (V(9.9, 3.3, 11.), V(12.4, 3.5, 8.), 0.25, 0.012),
        (V(10.4, 6.4, 8.), V(13.5, 7., 14.2), 0.5, 0.014),
        (V(14.8, 3.5, 8.), V(14.2, 3.4, 13.4), 0.35, 0.012),
        (V(16.2, 6.8, 8.), V(17.8, 7.2, 13.4), 0.4, 0.016),
        (V(8., 3.55, 8.), V(8.6, 3.6, 11.), 0.12, 0.01),
        (V(9.4, 7.2, -1.4), V(10.4, 7.4, -4.), 0.2, 0.014),
        (V(12.8, 3.4, -1.4), V(13.4, 3.5, -4.), 0.2, 0.012),
        (V(17.2, 7., -1.4), V(16.4, 7.3, -4.), 0.2, 0.014),
        (V(8.6, 3.5, -1.4), V(9.8, 3.4, -4.), 0.15, 0.01),
        (V(16.8, 11.2, -1.4), V(17.8, 10.8, -4.), 0.2, 0.014),
        (V(9.1, 11.4, -1.4), V(12., 11., -4.6), 0.3, 0.014),
    ] {
        cable(b, a, z, sag, r);
    }
    fairy(b, V(9.6, 3.62, 8.), V(17.6, 3.55, 13.4), 0.5, 15);
    fairy(b, V(13.5, 7., -13.), V(19.9, 6.4, -15.4), 0.45, 13);
    fairy(b, V(13.5, 6.9, -16.4), V(19.9, 6.6, -12.2), 0.5, 13);
    fairy(b, V(20., 3.6, 8.), V(13.5, 3.7, 11.6), 0.45, 12);
    rod(b, V(7.9, 3.62, 4.6), V(19.8, 3.62, 4.6), 0.014, PLATE, 0x2a2d30);
    // Ducts under the ceiling of the arcade, on hangers.
    b.slab(V(7.7, 3.2, 5.55), V(19.9, 3.55, 6.05), Paint(PLATE, 0x4a4e4e, 1.));
    for i in 0..7 {
        let x = 8.4 + 1.8 * i as f32;
        b.slab(V(x, 3.17, 5.52), V(x + 0.05, 3.7, 6.08), RUST);
    }
    // The back passage: pipes along the ceiling, one of them leaking for years.
    for (z, r, tint) in [(-10.85, 0.09, 0x4c3a30), (-11.1, 0.05, 0x3a4a46), (-12.35, 0.12, 0x4a4a46)] {
        for i in 0..4 {
            let x = 8.1 + 2.975 * i as f32;
            rod(b, V(x, 3.42, z), V(x + 2.975, 3.42, z), r, PLATE, tint);
            rod(b, V(x + 1.5, 3.42 + r, z), V(x + 1.5, 3.7, z), 0.012, PLATE, 0x2a2d30);
        }
    }
    // Exhaust of the kitchen: out of the wall, up past the flat, with a cap.
    let (x, z) = (16.62, 13.16);
    b.slab(V(x - 0.24, 2.9, z - 0.02), V(x + 0.24, 3.4, 13.4), Paint(PLATE, 0x5a554c, 1.));
    for i in 0..3 {
        let y = 3.1 + 1.9 * i as f32;
        rod(b, V(x, y, z - 0.02), V(x, y + 1.9, z - 0.02), 0.17, PLATE, 0x5a554c);
        rod(b, V(x, y + 1.84, z - 0.02), V(x, y + 1.92, z - 0.02), 0.19, PLATE, 0x3f3b35);
    }
    rod(b, V(x, 8.95, z - 0.02), V(x, 9.05, z - 0.02), 0.28, PLATE, 0x3f3b35);
}

fn roofs(b: &mut Builder) {
    // Low kerbs with a lead edge, where there is no railing.
    let lead = Paint(PLATE, 0x3c3f40, 1.);
    for (a, z) in [
        (V(6.9, 8., 7.92), V(20., 8.09, 8.)),
        (V(6.9, 12., 3.1), V(18.3, 12.09, 3.2)), (V(6.9, 12., -1.4), V(18.3, 12.09, -1.3)), (V(6.9, 12., -1.3), V(7., 12.09, 3.1)),
        (V(18.2, 12., -1.3), V(18.3, 12.09, 3.1)),
        (V(12., 16., -4.1), V(18.3, 16.09, -4.)), (V(18.2, 16., -10.6), V(18.3, 16.09, -4.1)),
        (V(6.5, 20., -10.7), V(13.5, 20.09, -10.6)), (V(13.4, 20., -17.), V(13.5, 20.09, -10.7)), (V(6.5, 20., -17.), V(13.4, 20.09, -16.9)),
        (V(13.5, 8., 13.4), V(20., 8.09, 13.5)), (V(13.5, 8., 16.9), V(20., 8.09, 17.)), (V(19.9, 8., 13.5), V(20., 8.09, 16.9)),
        (V(6.5, 8., -4.1), V(12., 8.09, -4.)),
    ] {
        b.slab(a, z, lead);
    }
    // KAIROS once owned the whole row. The sign stayed.
    let w = south(7.7);
    for x in [12.2, 14.4, 16.6] {
        w.rod(b, (x, 8., 0.), (x, 10.5, 0.), 0.035, 0x3a3d40);
        w.rod(b, (x, 10., 0.), (x, 8.05, -1.1), 0.025, 0x3a3d40);
    }
    for y in [9., 10.35] {
        w.slab(b, (11.9, y, -0.03), (16.9, y + 0.05, 0.03), FRAME);
    }
    if let Some(shape) = neon::find("KAIROS") {
        let tall = (4.6 * shape.tall / shape.wide).min(1.2);
        b.neon("KAIROS", V(14.4, 9.72, 7.76), X, tall, (0x2bb3ae, neon::partner(0x2bb3ae)));
    }
    // Pipes on blocks, and the hoods of old chimneys.
    for (a, z, r) in [
        (V(7.4, 12.16, 2.7), V(17.9, 12.16, 2.7), 0.06), (V(7.4, 12.14, 2.45), V(14.6, 12.14, 2.45), 0.035), (V(12.6, 16.16, -4.6), V(12.6, 16.16, -7.2), 0.06),
        (V(13.2, 20.16, -16.4), V(7.2, 20.16, -16.4), 0.06), (V(12.9, 20.14, -16.), V(12.9, 20.14, -11.2), 0.045), (V(14., 8.16, 16.5), V(19.5, 8.16, 16.5), 0.06),
        (V(7.2, 8.14, -4.5), V(11.7, 8.14, -4.5), 0.05),
    ] {
        rod(b, a, z, r, PLATE, 0x4a4742);
        let n = ((z - a).len() / 1.5) as i32;
        for i in 0..=n {
            let p = a + (z - a) * ((i as f32 + 0.15) / (n as f32 + 0.3));
            let floor = (a.1 / 4.).floor() * 4.;
            b.slab(V(p.0 - 0.09, floor, p.2 - 0.09), V(p.0 + 0.09, a.1 - r * 0.5, p.2 + 0.09), Paint(CONCRETE, 0x55534c, 1.));
        }
    }
    for (p, tall) in eastside::HOODS {
        rod(b, p, p + Y * tall, 0.09, PLATE, 0x4d463e);
        rod(b, p + Y * (tall + 0.04), p + Y * (tall + 0.09), 0.2, PLATE, 0x3a3834);
        rod(b, p, p + Y * 0.06, 0.16, PLATE, 0x34322e);
    }
    // Aerials and dishes.
    for (x, y, z, tall) in [(17.6, 12., 2.6, 4.2), (17.2, 12., 2.2, 3.), (17.6, 16., -10., 5.), (7., 20., -16.4, 5.5), (19.4, 8., 16.4, 3.2)] {
        rod(b, V(x, y, z), V(x, y + tall, z), 0.025, PLATE, 0x4a5157);
        for k in 0..4 {
            let (h, half) = (y + tall - 0.25 - 0.32 * k as f32, 0.55 - 0.1 * k as f32);
            rod(b, V(x - half, h, z), V(x + half, h, z), 0.009, PLATE, 0x4a5157);
        }
    }
    for (p, out) in [(V(6.75, 9., -9.9), V(-0.6, 0.5, 0.6)), (V(11.7, 13.2, -5.), V(-0.8, 0.5, 0.3)), (V(8.1, 12.7, 2.7), V(-0.4, 0.5, 0.7))] {
        let out = out.unit();
        rod(b, V(p.0, p.1 - 1., p.2), p, 0.025, PLATE, 0x4a5157);
        b.round(p + out * 0.1, V(0.9, 0.9, 0.9), PLASTER, |batch| tube(batch, p + out * 0.02, p + out * 0.14, 0.12, 0.42, 0x6f716a, 20));
        rod(b, p + out * 0.1, p + out * 0.5, 0.012, PLATE, 0x4a5157);
    }
}

/// Stairs, and the undersides of the bridges.
fn ways(b: &mut Builder) {
    flight(b, V(6.5, 0.1, 17.7), V(12.74, 4., 17.7), 1.4, [false, true]);
    // The wall beside it is the first one people see who turn right at the start.
    let south = westfront::wall(westfront::SOUTH, 17.);
    westfront::arm(b, south, 8.3, 3.62, 0.36);
    westfront::painted(b, south, 10.35, 3.52, 0.004, "LONG NIGHT", 0.055, 0x8a4a34);
    westfront::painted(b, south, 10.9, 2.98, 0.004, "ROOMS UPSTAIRS", 0.026, 0x7a7868);
    westfront::downpipe(b, south, 6.74, 0., 7.6);
    westfront::aircon(b, south, 9.35, 2.42);
    westfront::downpipe(b, south, 13.42, 0., 7.6);
    westfront::meters(b, south, 14.6, 0., 3);
    westfront::downpipe(b, south, 19.6, 0., 7.6);
    ironwork::slats(&mut south.bench(b, 16.9, 0.), ((-0.85, 1.2), (0.85, 2.4)), 0., 0.075, 0x454b4e, 61);
    let (side, u) = south.side(16.6);
    stacks::window(b, &side, u, 6., 0.75, 0.5);
    flight(b, V(19.8, 0.1, 12.7), V(13.5, 4., 12.7), 1.3, [false, true]);
    flight(b, V(14.64, 0.1, -17.7), V(8.4, 4., -17.7), 1.4, [false, true]);
    flight(b, V(19.15, 4.1, -16.2), V(19.15, 8., -10.6), 1.6, [true, false]);
    // Beams under the bridges, with crossed rods.
    for (x, z, y) in [([6.5, 9.6], [8., 11.], UP), (GALLERY, [-4., -1.4], UP), (BALCONY, [8., 13.4], UP), (BALCONY, [-4., -1.4], UP), (BALCONY, [-4., -1.4], 2. * UP)] {
        for s in x {
            let s = s.clamp(x[0] + 0.06, x[1] - 0.06);
            b.slab(V(s - 0.05, y - 0.32, z[0]), V(s + 0.05, y - 0.12, z[1]), RUST);
        }
        rod(b, V(x[0], y - 0.22, z[0]), V(x[1], y - 0.22, z[1]), 0.018, PLATE, 0x4a3a30);
        rod(b, V(x[1], y - 0.22, z[0]), V(x[0], y - 0.22, z[1]), 0.018, PLATE, 0x4a3a30);
    }
    // Brackets under the gallery where it has no pillars, posts under the landings.
    for z in [-4.4, -6.2, -8., -10.2] {
        rod(b, V(6.55, 3.68, z), V(7., 2.95, z), 0.03, PLATE, 0x3f3833);
    }
    for z in [7.86, 6.34, 2.86, -1.26] {
        b.slab(V(6.52, 3.5, z - 0.07), V(7.4, 3.7, z + 0.07), RUST);
        rod(b, V(6.6, 3.5, z), V(7.3, 2.6, z), 0.045, PLATE, 0x3f3833);
        b.slab(V(7.24, 2.45, z - 0.17), V(7.6, 2.62, z + 0.17), FRAME);
    }
    for (x, z) in [(13.66, 18.28), (12.86, 18.28), (5.62, -18.28), (8.3, -18.28)] {
        b.slab(V(x - 0.05, 0., z - 0.05), V(x + 0.05, 3.88, z + 0.05), FRAME);
    }
    // What stands along the railings. Nobody has a garden, everybody has plants.
    for (a, z, y, seed) in [
        (V(6.68, 0., 13.2), V(6.68, 0., 15.), UP, 2), (V(6.68, 0., 5.2), V(6.68, 0., 7.6), UP, 9), (V(6.68, 0., -7.6), V(6.68, 0., -5.4), UP, 14),
        (V(19.8, 0., 5.4), V(19.8, 0., 7.), UP, 23), (V(19.8, 0., -8.4), V(19.8, 0., -6.6), UP, 27), (V(9.2, 0., 16.8), V(11.8, 0., 16.8), UP, 33),
        (V(14.6, 0., -16.8), V(17., 0., -16.8), UP, 38),
    ] {
        pots(b, a + Y * y, z + Y * y, seed);
    }
    // Boards and carpets over some of the railings.
    for (x, z, long, look) in [
        (6.5, 6.3, 1.3, Paint(RIBBED, 0x4e4238, 1.)), (6.5, 0.4, 1.4, Paint(CARPET, 0x5c3430, 1. + CLOTH)), (6.5, -5.2, 1.3, Paint(RIBBED, 0x3a4a4c, 1.)),
        (20., 6.2, 1.4, Paint(CARPET, 0x3a4a5c, 1. + CLOTH)), (20., -7.4, 1.4, Paint(RIBBED, 0x4e4238, 1.)), (20., 1.2, 1.3, Paint(CARPET, 0x5a5238, 1. + CLOTH)),
        (6.5, 12.3, 1.2, Paint(CARPET, 0x6a4a34, 1. + CLOTH)),
    ] {
        b.brick(V(x, UP + 0.52, z), V(0.025, 0.86, long), look);
    }
}

/// Everything that hangs loose and moves in the wind (breeze.rs).
pub(super) fn hanging(l: &Level) -> Vec<Hanging> {
    let mut all = Vec::new();
    washing(&mut all, l);
    // Lanterns: middle, radius, colour, length of the cord, and how far they swing.
    let mut lamp = |p: V, r: f32, color: Option<u32>, cord: f32, far: f32| {
        let hook = p + Y * (r * 1.15 + cord);
        let way = V((p.0 * 5. + p.2).sin(), 0., (p.0 * 5. + p.2).cos());
        all.push(Hanging::new(hook, way, far, 2.6 - cord, |b| lantern(b, p, r, color, cord)));
    };
    // Fish Lane, by the side door.
    lamp(V(9.05, 2.55, 10.72), 0.17, Some(0xd84a2c), 0.6, 0.09);
    lamp(V(11., 2.55, 10.72), 0.17, None, 0.6, 0.09);
    // In front of the noodle kitchen, a row of them under the tin.
    for (i, z) in [12.0, 12.5, 13.5, 14.0].into_iter().enumerate() {
        lamp(V(5.72, 2.5, z), 0.15, (i != 2).then_some(0xe05a30), 0.18, 0.12);
    }
    // The arcade: a line down the middle.
    for (i, x) in [9.2, 11.1, 13., 14.9, 16.8, 18.7].into_iter().enumerate() {
        let color = [Some(0xe8602c), Some(0xe8602c), None, Some(0xe8602c), None, Some(0xe8602c)][i];
        lamp(V(x, 2.95, 4.6), 0.2, color, 0.52, 0.05);
    }
    // Above the counter of the diner.
    for x in [8.3, 9.4, 10.5] {
        lamp(V(x, 2.35, 15.), 0.13, Some(0xe86a34), 1.05, 0.012);
    }
    // Cloths above the doors of the diner, cut in three.
    for (w, t, tint) in [(west(6.62), 13., 0x5a2420), (east(13.38), 15., 0x2c3c52), (north(11.12), 10., 0x2c3c52)] {
        for k in 0..3 {
            let a = t - 0.72 + 0.49 * k as f32;
            all.push(Hanging::new(w.at(a + 0.23, 2.46, 0.), w.out, 0.1, 2.1 + 0.2 * k as f32, |b| {
                w.slab(b, (a, 1.98, -0.01), (a + 0.46, 2.46, 0.004), Paint(CARPET, tint, 1. + CLOTH));
            }));
        }
    }
    // And one, longer on one side, into the cook's flat.
    for k in 0..7 {
        let (a, long) = (13.82 + 0.225 * k as f32, if k < 2 { 1.9 } else { 0.5 });
        let (w, d) = (west(13.6), -0.012 * (k % 2) as f32);
        all.push(Hanging::new(w.at(a + 0.1, UP + 2.46, d), w.out, 0.05, 1.9 - 0.3 * long, |b| {
            w.slab(b, (a, UP + 2.46 - long, d), (a + 0.215, UP + 2.46, 0.012), Paint(CARPET, 0x6a4a34, 1. + CLOTH));
        }));
    }
    all
}

/// Sheets and shirts on their lines, across the lanes and on the terraces.
fn washing(all: &mut Vec<Hanging>, l: &Level) {
    for (i, s) in l.sheets.iter().enumerate().filter(|(_, s)| eastside::inside(s.p)) {
        let i = i as i32;
        let tint = pick(&[0x9a968c, 0x6e3a38, 0x3c536a, 0x8c7848, 0x8a8f92, 0x4f5f4a, 0x7a6a78], i * 5);
        let along = if s.h.0 > s.h.2 { X } else { Z };
        let out = V(along.2, 0., along.0);
        let (top, tall, wide) = (s.top(), s.h.1 * 2., s.h.dot(along) * 2.);
        let from = s.p - along * (wide * 0.5);
        let folds = 22;
        let at = |u: f32, v: f32| {
            let wave = (u * 21. + i as f32).sin() * 0.6 + (u * 9. + i as f32 * 2.).sin();
            let hem = (u * 7. + i as f32).sin() * 0.05 * v;
            let p = from + along * (wide * u) + out * (wave * (0.012 + 0.05 * v));
            V(p.0, top - tall * v + hem, p.2)
        };
        all.push(Hanging::new(V(s.p.0, top, s.p.2), out, 0.09, 1.5 + 0.3 * chance(i), |b| {
            b.round(s.p, along * wide + out * 0.2 + Y * tall, CARPET, |batch| {
                batch.color(tint, 1. + CLOTH);
                for k in 0..folds {
                    for j in 0..3 {
                        let (u, w) = (k as f32 / folds as f32, (k + 1) as f32 / folds as f32);
                        let (v, y) = (j as f32 / 3., (j + 1) as f32 / 3.);
                        let c = [at(u, v), at(u, y), at(w, y), at(w, v)];
                        for (side, order) in [(1., [0, 1, 2, 3]), (-1., [3, 2, 1, 0])] {
                            for q in order {
                                let (u, v) = ([u, u, w, w][q], [v, y, y, v][q]);
                                let slope = at(u + 0.01, v) - at(u - 0.01, v);
                                let n = V(-slope.2, 0., slope.0).unit() * side;
                                batch.normal(n.0, n.1, n.2);
                                batch.vertex(c[q] + n * 0.006);
                            }
                        }
                    }
                }
            });
            for t in [0.12, 0.88] {
                let p = from + along * (wide * t);
                b.brick(V(p.0, top + 0.01, p.2), along * 0.015 + out * 0.03 + Y * 0.07, Paint(WOOD, 0x8a6a48, 1.));
            }
        }));
    }
    for (n, (a, z)) in eastside::LINES.into_iter().enumerate() {
        // Shirts and trousers wherever no sheet hangs.
        let (long, along) = ((z - a).len(), (z - a).unit());
        let mut t = 0.45;
        for i in 0.. {
            let seed = n as i32 * 31 + i * 7;
            t += 0.12 + 0.5 * chance(seed);
            if t > long - 0.45 {
                break;
            }
            let p = a + along * t;
            let taken = l.sheets.iter().any(|s| (s.p - p).flat().len() < s.h.0.max(s.h.2) + 0.42 && (s.top() - p.1).abs() < 0.3);
            if !taken {
                let along = along.flat().unit();
                all.push(Hanging::new(p, V(along.2, 0., -along.0), 0.14, 1.9 + 0.5 * chance(seed + 3), |b| garment(b, p, along, seed)));
                t += 0.62;
            }
        }
    }
}

/// Something to wear, hung up by its shoulders or its waist.
fn garment(b: &mut Builder, p: V, along: V, seed: i32) {
    const SHIRT: [[(f32, f32); 4]; 3] = [
        [(-0.23, 0.), (0.23, 0.), (0.25, 0.7), (-0.25, 0.7)],
        [(-0.23, 0.), (-0.23, 0.21), (-0.4, 0.5), (-0.52, 0.42)],
        [(0.23, 0.), (0.23, 0.21), (0.38, 0.52), (0.5, 0.45)],
    ];
    const TROUSERS: [[(f32, f32); 4]; 3] = [
        [(-0.2, 0.), (0.2, 0.), (0.23, 0.27), (-0.23, 0.27)],
        [(-0.23, 0.27), (-0.01, 0.27), (-0.05, 1.02), (-0.22, 1.02)],
        [(0.23, 0.27), (0.01, 0.27), (0.07, 1.), (0.24, 1.)],
    ];
    let shape = if chance(seed + 1) < 0.6 { SHIRT } else { TROUSERS };
    let tint = pick(&[0x7d7a72, 0x2f3f52, 0x6a3a34, 0x3a3c40, 0x5c6a58, 0x8a7a50, 0x4c5a66], seed);
    let out = V(along.2, 0., -along.0);
    let lean = (chance(seed + 2) - 0.5) * 0.12;
    b.round(p - Y * 0.5, along.abs() * 1.1 + out.abs() * 0.25 + Y * 1.1, CARPET, |batch| {
        for quad in shape {
            // In strips, so that the cloth can bend.
            const N: i32 = 4;
            let at = |u: f32, v: f32| {
                let mix = |a: (f32, f32), b: (f32, f32), t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                let (x, y) = mix(mix(quad[0], quad[1], u), mix(quad[3], quad[2], u), v);
                let bend = ((x * 17. + seed as f32).sin() * 0.03 + (x * 41.).sin() * 0.012) * (0.3 + y) + lean * y;
                (p + along * x - Y * y + out * bend, x)
            };
            for i in 0..N {
                for k in 0..N {
                    let (u, w, v, y) = (i as f32 / N as f32, (i + 1) as f32 / N as f32, k as f32 / N as f32, (k + 1) as f32 / N as f32);
                    let c = [at(u, v), at(u, y), at(w, y), at(w, v)];
                    for (side, order) in [(1f32, [0usize, 1, 2, 3]), (-1., [3, 2, 1, 0])] {
                        batch.color(tint, 1. + CLOTH);
                        for q in order {
                            let slope = (c[q].1 * 17. + seed as f32).cos() * 0.5;
                            let n = (out - along * slope).unit() * side;
                            batch.normal(n.0, n.1, n.2);
                            batch.vertex(c[q].0 + n * 0.005);
                        }
                    }
                }
            }
        }
    });
    for x in [-0.17, 0.17] {
        b.brick(p + along * x + Y * 0.012, along.abs() * 0.015 + out.abs() * 0.03 + Y * 0.07, Paint(WOOD, 0x8a6a48, 1.));
    }
}

// ---------------------------------------------------------------------------
// Furniture that belongs to the shops
// ---------------------------------------------------------------------------

fn furniture(b: &mut Builder, fit: Fit, low: V, high: V) {
    let size = high - low;
    let mid = (low + high) * 0.5;
    match fit {
        Fit::Counter => {
            // Tiles below, a worn wooden top that sticks out, a rail for the feet.
            b.slab(low, V(high.0, high.1 - 0.06, high.2), Paint(TILES, 0x3d5048, 0.8));
            b.slab(V(low.0 - 0.08, high.1 - 0.06, low.2 - 0.1), V(high.0 + 0.08, high.1, high.2 + 0.04), Paint(WOOD, 0x5e4430, 0.5));
            rod(b, V(low.0 + 0.1, 0.2, low.2 - 0.12), V(high.0 - 0.1, 0.2, low.2 - 0.12), 0.02, PLATE, 0x8a7040);
        }
        // The shelves above it are photographed (Pantry in clutter.rs).
        Fit::Bar if assets::has("extra-street.ncl") => {
            b.slab(low, V(high.0, high.1 - 0.04, high.2), Paint(TILES, 0x4a544c, 0.9));
            b.slab(V(low.0, high.1 - 0.04, low.2 - 0.02), high, Paint(PLATE, 0x82847c, 0.6));
        }
        Fit::Bar => {
            // Shelves with bottles and bowls against the wall.
            b.slab(low, high, Paint(WOOD, 0x4a3426, 0.9));
            for k in 0..3 {
                let y = high.1 + 0.42 + 0.42 * k as f32;
                b.slab(V(low.0 + 0.1, y - 0.03, high.2 - 0.24), V(high.0 - 0.1, y, high.2), Paint(WOOD, 0x4a3426, 0.9));
                let mut x = low.0 + 0.2;
                let mut n = k * 40;
                while x < high.0 - 0.2 {
                    n += 1;
                    let r = |j: i32| chance(n * 9 + j);
                    let p = V(x, y, high.2 - 0.12);
                    if r(0) < 0.62 {
                        let tint = pick(&[0x2c4a34, 0x5a3420, 0x6a6a5c, 0x22343c, 0x7a5a2c], n);
                        let tall = 0.2 + 0.09 * r(1);
                        b.round(p + Y * 0.12, V(0.09, 0.3, 0.09), PLASTER, |batch| {
                            tube(batch, p, p + Y * (tall * 0.66), 0.034, 0.032, tint, 8);
                            tube(batch, p + Y * (tall * 0.66), p + Y * tall, 0.03, 0.011, tint, 8);
                        });
                        x += 0.09 + 0.05 * r(2);
                    } else {
                        // Bowls, one in the other.
                        b.round(p + Y * 0.06, V(0.16, 0.14, 0.16), PLASTER, |batch| tube(batch, p, p + Y * (0.06 + 0.1 * r(1)), 0.045, 0.08, pick(&[0x9a9688, 0x7a2c22, 0x3c5a68], n), 12));
                        x += 0.2;
                    }
                }
            }
        }
        Fit::Fridge => {
            b.slab(low, high, Paint(PLATE, 0x3a4a4c, 0.7));
            let w = north(low.2);
            w.slab(b, (low.0 + 0.06, 0.25, 0.), (high.0 - 0.06, high.1 - 0.25, 0.02), Paint(SHELF, 0x4a6a70, 1.));
            w.slab(b, (low.0 + 0.04, 0.2, 0.), (high.0 - 0.04, 0.25, 0.05), CHROME);
            w.slab(b, (low.0 + 0.05, high.1 - 0.22, 0.), (high.0 - 0.05, high.1 - 0.05, 0.02), Paint(GLOW, 0x1d4650, 1.));
            w.text(b, mid.0, high.1 - 0.1, 0.024, "ICE COLD", 0.0115, 0xbfeef2);
            w.rod(b, (high.0 - 0.1, 0.7, 0.05), (high.0 - 0.1, 1.3, 0.05), 0.012, 0x9a9c98);
        }
        Fit::Table => {
            b.slab(V(low.0, high.1 - 0.04, low.2), high, Paint(PLASTER, 0x6a3a2e, 0.5));
            rod(b, V(mid.0, low.1, mid.2), V(mid.0, high.1 - 0.04, mid.2), 0.035, PLATE, 0x3a3d40);
            rod(b, V(mid.0, low.1, mid.2), V(mid.0, low.1 + 0.03, mid.2), 0.2, PLATE, 0x3a3d40);
            // Chopsticks, sauce, and a bowl nobody took away.
            let p = V(mid.0 + 0.12, high.1, mid.2 - 0.08);
            b.round(p + Y * 0.05, V(0.18, 0.1, 0.18), PLASTER, |batch| tube(batch, p, p + Y * 0.075, 0.045, 0.085, 0x9a9688, 14));
            let q = V(mid.0 - 0.16, high.1, mid.2 + 0.1);
            rod(b, q, q + Y * 0.12, 0.028, PLASTER, 0x2c2420);
            rod(b, V(q.0 + 0.06, high.1 + 0.02, q.2), V(q.0 + 0.1, high.1 + 0.19, q.2 + 0.03), 0.004, WOOD, 0x8a6a44);
        }
        Fit::Stove => {
            b.slab(low, high, Paint(PLATE, 0x56534c, 0.7));
            let w = south(high.2);
            let n = (size.0 / 0.8).round() as i32;
            for i in 0..n {
                let x = low.0 + size.0 * (i as f32 + 0.5) / n as f32;
                w.slab(b, (x - 0.34, 0.12, 0.), (x + 0.34, 0.62, 0.02), Paint(PLATE, 0x3a3834, 1.));
                w.rod(b, (x - 0.24, 0.56, 0.05), (x + 0.24, 0.56, 0.05), 0.012, 0x9a9c98);
                w.rod(b, (x, 0.78, 0.), (x, 0.78, 0.04), 0.026, 0x121314);
                // Blue flames, and a pot that has not been cold for years.
                let p = V(x, high.1, mid.2);
                b.round(p, V(0.6, 0.3, 0.6), GLOW, |batch| tube(batch, p, p + Y * 0.02, 0.12, 0.12, 0x2a58c8, 16));
                let (r, tall) = ([0.29, 0.24, 0.29, 0.2][i as usize % 4], [0.42, 0.3, 0.5, 0.16][i as usize % 4]);
                rod(b, p + Y * 0.05, p + Y * (0.05 + tall), r, PLATE, 0x6d6a62);
                rod(b, p + Y * (0.05 + tall), p + Y * (0.07 + tall), r * 1.04, PLATE, 0x86837a);
                if i % 2 == 0 {
                    rod(b, p + Y * (0.075 + tall), p + Y * (0.085 + tall), r * 0.92, PLASTER, 0x7a4a22);
                } else {
                    rod(b, p + V(0., 0.2, r), p + V(0., 0.24, r + 0.3), 0.014, WOOD, 0x3a2a1c);
                }
            }
            // The hood, black with fat, and tools on a rail in front of the tiles.
            b.slab(V(low.0 - 0.05, 1.98, low.2), V(high.0 + 0.05, 2.32, high.2 + 0.06), Paint(PLATE, 0x6b675e, 0.7));
            b.slab(V(16.42, 2.32, low.2), V(16.82, 3.7, low.2 + 0.4), Paint(PLATE, 0x6f706a, ZINC));
            w.slab(b, (low.0 + 0.2, 1.955, -0.4), (high.0 - 0.2, 1.98, -0.3), Paint(GLOW, 0xffd8a0, 1.));
            rod(b, V(low.0, 1.62, low.2 + 0.05), V(high.0, 1.62, low.2 + 0.05), 0.011, PLATE, 0x8a8a84);
            for i in 0..9 {
                let x = low.0 + 0.2 + i as f32 * 0.34;
                let long = 0.24 + 0.16 * chance(i * 3);
                rod(b, V(x, 1.62 - long, low.2 + 0.06), V(x, 1.61, low.2 + 0.06), 0.008, PLATE, 0x7a7a74);
                rod(b, V(x, 1.6 - long, low.2 + 0.05), V(x, 1.6 - long, low.2 + 0.09), 0.05 + 0.03 * chance(i), PLATE, 0x7a7a74);
            }
        }
        Fit::Sink => {
            b.slab(low, V(high.0, high.1 - 0.05, high.2), Paint(PLATE, 0x5c5f5c, 0.72));
            b.slab(V(low.0, high.1 - 0.05, low.2), high, CHROME);
            b.slab(V(low.0 + 0.12, high.1, low.2 + 0.1), V(mid.0 + 0.1, high.1 + 0.004, high.2 - 0.08), Paint(PLATE, 0x15181a, 0.6));
            rod(b, V(mid.0 - 0.2, high.1, low.2 + 0.06), V(mid.0 - 0.2, high.1 + 0.28, low.2 + 0.06), 0.014, PLATE, 0x9a9c98);
            rod(b, V(mid.0 - 0.2, high.1 + 0.28, low.2 + 0.06), V(mid.0 - 0.2, high.1 + 0.25, low.2 + 0.26), 0.012, PLATE, 0x9a9c98);
            // Clean on one side, everything else on the other.
            for k in 0..6 {
                let p = V(high.0 - 0.28, high.1 + 0.025 * k as f32, mid.2 + 0.02 * chance(k));
                b.round(p, V(0.28, 0.03, 0.28), PLASTER, |batch| tube(batch, p, p + Y * 0.018, 0.08, 0.12, 0x9a978a, 14));
            }
        }
        Fit::Freezer => {
            b.slab(low, high, Paint(PLASTER, 0x7d827c, 0.7));
            b.slab(V(low.0 - 0.02, high.1 - 0.09, low.2 - 0.02), V(high.0 + 0.02, high.1, high.2), Paint(PLASTER, 0x8d918a, 0.6));
            north(low.2).slab(b, (mid.0 - 0.1, high.1 - 0.2, 0.), (mid.0 + 0.1, high.1 - 0.12, 0.04), CHROME);
            north(low.2).slab(b, (low.0 + 0.06, 0.1, 0.), (low.0 + 0.1, 0.13, 0.01), Paint(GLOW, 0x40c070, 1.));
        }
        Fit::Game => {
            // An arcade machine, its face to the north.
            let side = Paint(PLASTER, pick(&[0x1f3a52, 0x52203a], (low.0 * 3.) as i32), 0.6);
            b.slab(low, V(high.0, 0.9, high.2), side);
            b.slab(V(low.0, 0.9, low.2 + 0.3), high, side);
            let w = north(low.2 + 0.3);
            w.slab(b, (low.0 + 0.05, 0.98, 0.), (high.0 - 0.05, 1.5, 0.02), Paint(SCREEN, pick(&[0x40e0c0, 0xf0b040, 0xe05090], (low.0 * 7.) as i32), 1.));
            w.slab(b, (low.0, 1.6, 0.), (high.0, high.1, 0.14), Paint(GLOW, pick(&[0x2a9ab0, 0xb03a68], (low.0 * 5.) as i32), 1.));
            w.slab(b, (low.0, 1.5, 0.), (high.0, 1.6, 0.1), side);
            // Sticks and buttons.
            for (i, x) in [0.2, 0.5].into_iter().enumerate() {
                let p = V(low.0 + x * size.0 / 0.7, 0.9, low.2 + 0.12);
                // One of them is moved by whoever plays (rooms/tube.rs).
                if (p - cabinet::STICK).len() > 0.05 {
                    rod(b, p, p + Y * 0.09, 0.007, PLATE, 0x8a8a84);
                    rod(b, p + Y * 0.08, p + Y * 0.115, 0.02, PLASTER, [0xb02a20, 0x2060b0][i]);
                }
                for k in 0..3 {
                    let q = p + V(0.09 + 0.045 * k as f32, 0., -0.03 + 0.02 * k as f32);
                    rod(b, q, q + Y * 0.012, 0.014, GLOW, [0xc08030, 0x30a060, 0xb03030][k]);
                }
            }
            b.slab(V(mid.0 - 0.1, 0.35, low.2 - 0.005), V(mid.0 + 0.1, 0.62, low.2), CHROME);
        }
        Fit::Cage => {
            // The counter of the pawnbroker, with a grille up to the ceiling.
            b.slab(low, V(high.0, high.1 - 0.05, high.2), Paint(WOOD, 0x3d2a20, 0.8));
            b.slab(V(low.0 - 0.05, high.1 - 0.05, low.2), V(high.0 + 0.05, high.1, high.2 + 0.05), Paint(WOOD, 0x4e3828, 0.5));
            for z in [low.2 + 0.03, mid.2 - 0.32, mid.2 + 0.32, high.2 - 0.03] {
                b.slab(V(mid.0 - 0.025, high.1, z - 0.025), V(mid.0 + 0.025, 2.6, z + 0.025), FRAME);
            }
            b.slab(V(mid.0 - 0.025, 2.55, low.2), V(mid.0 + 0.025, 2.6, high.2), FRAME);
            b.slab(V(mid.0 - 0.025, 1.36, low.2), V(mid.0 + 0.025, 1.4, high.2), FRAME);
            let n = 24;
            for i in 0..=n {
                let z = low.2 + size.2 * i as f32 / n as f32;
                // A window to pass things through.
                let from = if (z - mid.2).abs() < 0.32 { 1.4 } else { high.1 };
                rod(b, V(mid.0, from, z), V(mid.0, 2.55, z), 0.006, PLATE, 0x6a5c40);
            }
            let w = east(mid.0 + 0.02);
            w.slab(b, (low.2 + 0.35, 2.32, 0.), (high.2 - 0.35, 2.54, 0.04), Paint(WOOD, 0x2a1d16, 1.));
            w.text(b, mid.2, 2.47, 0.044, "MEMORIES IN - CASH OUT", 0.0115, 0x4fd0a0);
        }
        Fit::Display => {
            // Things in the window, on steps of velvet.
            b.slab(low, high, Paint(WOOD, 0x3d2a20, 0.8));
            b.slab(V(low.0, high.1, low.2 + 0.05), V(low.0 + 0.3, high.1 + 0.012, high.2 - 0.05), Paint(CARPET, 0x4a1f28, 1. + CLOTH));
            for i in 0..11 {
                let r = |k: i32| chance(i * 7 + k + low.0 as i32);
                let t = (i as f32 + 0.5) / 11.;
                let p = if size.0 > size.2 { V(low.0 + size.0 * t, high.1 + 0.012, mid.2) } else { V(mid.0 - 0.05 + 0.1 * r(0), high.1 + 0.012, low.2 + size.2 * t) };
                match i % 4 {
                    // A watch on a stand, a ring box, a gold cup, a mechanical hand.
                    0 => {
                        rod(b, p, p + Y * 0.12, 0.03, CARPET, 0x2a2028);
                        rod(b, p + Y * 0.07, p + Y * 0.09, 0.036, PLATE, 0xa08a4c);
                    }
                    1 => b.brick(p + Y * 0.03, V(0.08, 0.06, 0.08), Paint(PLASTER, 0x5a2030, 0.6)),
                    2 => b.round(p + Y * 0.08, V(0.14, 0.2, 0.14), PLATE, |batch| {
                        tube(batch, p, p + Y * 0.07, 0.04, 0.012, 0xa8883c, 12);
                        tube(batch, p + Y * 0.07, p + Y * 0.17, 0.018, 0.055, 0xa8883c, 12);
                    }),
                    _ => limb(b, p, 0.3),
                }
            }
        }
        Fit::Glass => {
            // A glass case with a light in it.
            b.slab(low, V(high.0, low.1 + 0.4, high.2), Paint(WOOD, 0x3d2a20, 0.8));
            b.slab(V(low.0, low.1 + 0.4, low.2), V(high.0, high.1, low.2 + 0.02), Paint(CARPET, 0x2a1a20, 1. + CLOTH));
            for (x, z) in [(low.0, high.2 - 0.03), (high.0 - 0.03, high.2 - 0.03), (low.0, low.2), (high.0 - 0.03, low.2)] {
                b.slab(V(x, low.1 + 0.4, z), V(x + 0.03, high.1, z + 0.03), Paint(PLATE, 0x8a7040, 0.6));
            }
            b.slab(V(low.0, high.1 - 0.03, low.2), high, Paint(PLATE, 0x8a7040, 0.6));
            b.slab(V(low.0 + 0.05, high.1 - 0.045, low.2 + 0.06), V(high.0 - 0.05, high.1 - 0.03, low.2 + 0.1), Paint(GLOW, 0xffe0b0, 1.));
            for i in 0..5 {
                let p = V(low.0 + 0.2 + (size.0 - 0.4) * i as f32 / 4., low.1 + 0.4, mid.2);
                // Memories, labelled and priced.
                rod(b, p, p + Y * 0.2, 0.035, GLOW, pick(&[0x2a8ab0, 0x5a3ab0, 0x2ab080, 0xb0603a], i));
                rod(b, p, p + Y * 0.03, 0.045, PLATE, 0x8a8a84);
                rod(b, p + Y * 0.19, p + Y * 0.22, 0.045, PLATE, 0x8a8a84);
            }
        }
        Fit::Shelf => {
            // Boards with whatever people brought in.
            let along_x = size.0 > size.2;
            for t in [low, V(if along_x { high.0 - 0.04 } else { low.0 }, low.1, if along_x { low.2 } else { high.2 - 0.04 })] {
                b.slab(t, V(if along_x { t.0 + 0.04 } else { high.0 }, high.1, if along_x { high.2 } else { t.2 + 0.04 }), Paint(WOOD, 0x4a3426, 0.9));
            }
            for k in 0..5 {
                let y = low.1 + 0.06 + (size.1 - 0.1) * k as f32 / 4.;
                b.slab(V(low.0, y, low.2), V(high.0, y + 0.03, high.2), Paint(WOOD, 0x4a3426, 0.9));
            }
        }
        Fit::Limbs => {
            // A lit cabinet full of arms. Some still move their fingers at night.
            b.slab(low, V(high.0, low.1 + 0.5, high.2), Paint(PLATE, 0x6a7674, 0.7));
            b.slab(V(low.0, low.1 + 0.5, low.2), V(high.0, high.1, low.2 + 0.03), Paint(PLATE, 0x3c4a4c, 0.8));
            let n = 4;
            for i in 0..=n {
                let x = low.0 + (size.0 - 0.04) * i as f32 / n as f32;
                b.slab(V(x, low.1 + 0.5, low.2), V(x + 0.04, high.1, high.2), CHROME);
            }
            b.slab(V(low.0, high.1 - 0.05, low.2), high, CHROME);
            b.slab(V(low.0, low.1 + 1.22, low.2), V(high.0, low.1 + 1.25, high.2 - 0.03), CHROME);
            b.slab(V(low.0 + 0.05, high.1 - 0.07, high.2 - 0.08), V(high.0 - 0.05, high.1 - 0.05, high.2 - 0.05), Paint(GLOW, 0x9ff0f0, 1.));
            for i in 0..n * 3 {
                for (k, y) in [low.1 + 0.5, low.1 + 1.25].into_iter().enumerate() {
                    if chance(i * 3 + k as i32) < 0.25 {
                        continue;
                    }
                    let x = low.0 + size.0 * (i as f32 + 0.5) / (n * 3) as f32;
                    limb(b, V(x, y, low.2 + 0.2 + 0.05 * chance(i)), 0.52 + 0.08 * chance(i + 40));
                }
            }
        }
        Fit::Desk => {
            b.slab(low, V(high.0, high.1 - 0.05, high.2), Paint(PLATE, 0x6a7876, 0.7));
            b.slab(V(low.0 - 0.05, high.1 - 0.05, low.2 - 0.05), high + V(0.05, 0., 0.05), Paint(PLASTER, 0x9aa09c, 0.4));
            east(high.0).slab(b, (low.2 + 0.1, 0.3, 0.), (high.2 - 0.1, 0.36, 0.01), Paint(GLOW, 0x3fc8c0, 1.));
        }
        Fit::Boards => backstreet::boards(b, low, high),
        Fit::Bins => backstreet::bins(b, low, high),
        Fit::Skylight => {
            // Wired glass over somebody's kitchen, warm from below.
            b.slab(low, V(high.0, high.1 - 0.06, high.2), Paint(CONCRETE, 0x45443f, 1.));
            b.slab(V(low.0 + 0.08, high.1 - 0.06, low.2 + 0.08), V(high.0 - 0.08, high.1 - 0.03, high.2 - 0.08), Paint(WINDOW, 0xc08040, 1.));
            let n = 3;
            for i in 0..=n {
                let x = low.0 + (size.0 - 0.05) * i as f32 / n as f32;
                b.slab(V(x, high.1 - 0.06, low.2), V(x + 0.05, high.1, high.2), FRAME);
            }
            for z in [low.2, mid.2 - 0.025, high.2 - 0.05] {
                b.slab(V(low.0, high.1 - 0.06, z), V(high.0, high.1 - 0.005, z + 0.05), FRAME);
            }
        }
        Fit::Tank => {
            let r = size.0 * 0.5;
            rod(b, V(mid.0, low.1 + 0.5, mid.2), V(mid.0, high.1 - 0.12, mid.2), r, PLATE, 0x54483c);
            rod(b, V(mid.0, high.1 - 0.12, mid.2), V(mid.0, high.1, mid.2), r * 0.9, PLATE, 0x3f3a34);
            for (x, z) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                b.slab(V(mid.0 + x * r * 0.66 - 0.05, low.1, mid.2 + z * r * 0.66 - 0.05), V(mid.0 + x * r * 0.66 + 0.05, low.1 + 0.5, mid.2 + z * r * 0.66 + 0.05), FRAME);
            }
            for k in 1..4 {
                let y = low.1 + 0.5 + (size.1 - 0.62) * k as f32 / 4.;
                rod(b, V(mid.0, y - 0.03, mid.2), V(mid.0, y + 0.03, mid.2), r * 1.02, PLATE, 0x35302a);
            }
        }
        Fit::Cooler => {
            // An air conditioner as big as a car, on rails.
            b.slab(low + Y * 0.12, high, Paint(RIBBED, 0x4d5454, 1.));
            b.slab(V(low.0 + 0.1, low.1, low.2), V(low.0 + 0.25, low.1 + 0.12, high.2), FRAME);
            b.slab(V(high.0 - 0.25, low.1, low.2), V(high.0 - 0.1, low.1 + 0.12, high.2), FRAME);
            for s in [-0.25, 0.25] {
                let p = V(mid.0 + size.0 * s, high.1, mid.2);
                let r = (size.0 * 0.21).min(size.2 * 0.42);
                rod(b, p, p + Y * 0.08, r, PLATE, 0x2b2f31);
                b.round(p + Y * 0.09, V(r * 2., 0.05, r * 2.), PLATE, |batch| {
                    for k in 1..=4 {
                        district::ring(batch, p + Y * 0.092, Z, X, r * 0.24 * k as f32, 0.02, 0x6a665c, 24);
                    }
                });
            }
        }
    }
}

/// A mechanical forearm with a hand, standing on its cut end.
fn limb(b: &mut Builder, p: V, tall: f32) {
    let tint = pick(&[0x8a8d88, 0x4a4e50, 0x9a7a50, 0x7a6a5c], (p.0 * 53. + p.2 * 17. + p.1 * 7.) as i32);
    let r = tall * 0.09;
    b.round(p + Y * (tall * 0.5), V(0.2, tall, 0.2), PLATE, |batch| {
        tube(batch, p, p + Y * (tall * 0.08), r * 1.3, r * 1.3, 0x2a2d30, 10);
        tube(batch, p + Y * (tall * 0.08), p + Y * (tall * 0.55), r * 1.25, r * 0.8, tint, 10);
        tube(batch, p + Y * (tall * 0.55), p + Y * (tall * 0.6), r * 0.6, r * 0.6, 0x2a2d30, 8);
        tube(batch, p + Y * (tall * 0.6), p + Y * (tall * 0.78), r * 0.8, r * 1.05, tint, 8);
        for k in 0..4 {
            let a = p + V((k as f32 - 1.5) * r * 0.55, tall * 0.77, 0.);
            let bend = 0.3 + 0.5 * chance(k + (p.0 * 31.) as i32);
            let m = a + Y * (tall * 0.1);
            tube(batch, a, m, r * 0.24, r * 0.22, tint, 6);
            tube(batch, m, m + V(0., (1. - bend) * tall * 0.1, bend * tall * 0.09), r * 0.21, r * 0.15, 0x3a3d40, 6);
        }
    });
}

/// The sleepers of the hotel: shells of moulded plastic, a mattress, a lamp, a curtain.
fn capsules(b: &mut Builder) {
    use eastside::{CAPSULES, CAPSULE_SHUT};
    let shell = Paint(PLATE, 0x74797c, 0.45);
    for (low, high) in eastside::capsule_boards() {
        b.slab(low, high, shell);
    }
    for (i, (low, high)) in CAPSULES.iter().map(|c| (c.0, c.1)).enumerate() {
        let n = i as i32;
        let w = south(high.2);
        let mid = (low.0 + high.0) * 0.5;
        // A lip around the opening.
        for (a, z) in [((low.0, low.1), (low.0 + 0.05, high.1)), ((high.0 - 0.05, low.1), (high.0, high.1)), ((low.0, high.1 - 0.05), (high.0, high.1)), ((low.0, low.1), (high.0, low.1 + 0.05))] {
            w.slab(b, (a.0, a.1, -0.03), (z.0, z.1, 0.03), Paint(PLATE, 0x8d9290, 0.4));
        }
        w.text(b, high.0 - 0.13, high.1 + 0.015, 0.032, &format!("{:02}", i + 1), 0.0085, 0x58d0e0);
        if CAPSULE_SHUT.contains(&i) {
            // Somebody is asleep in there.
            w.slab(b, (low.0 + 0.05, low.1 + 0.05, -0.05), (high.0 - 0.05, high.1 - 0.05, -0.02), Paint(PLATE, 0x4e5a64, 0.6));
            w.slab(b, (mid - 0.03, low.1 + 0.4, -0.02), (mid + 0.03, low.1 + 0.6, 0.01), CHROME);
            w.slab(b, (low.0 + 0.1, high.1 - 0.12, -0.02), (low.0 + 0.16, high.1 - 0.1, -0.012), Paint(GLOW, 0xd04030, 1.));
            continue;
        }
        b.slab(V(low.0 + 0.04, low.1, low.2 + 0.05), V(high.0 - 0.04, low.1 + 0.1, high.2 - 0.12), Paint(LEATHER, pick(&[0x6a6e70, 0x5e6a74, 0x746a62], n), 1.));
        b.slab(V(low.0 + 0.2, low.1 + 0.1, low.2 + 0.1), V(high.0 - 0.2, low.1 + 0.2, low.2 + 0.45), Paint(LEATHER, 0x8a8c88, 1.));
        // The panel at the head end: a light, a clock, a screen that shows the sea.
        b.slab(V(low.0 + 0.06, high.1 - 0.06, low.2 + 0.1), V(low.0 + 0.1, high.1 - 0.03, high.2 - 0.6), Paint(GLOW, pick(&[0xffc890, 0x9fd8ff, 0xffa060], n * 3), 1.));
        south(low.2).slab(b, (mid - 0.22, low.1 + 0.52, 0.), (mid + 0.22, low.1 + 0.82, 0.02), Paint(SCREEN, 0x3a90b0, 1.));
        // The curtain is pushed to one side.
        let side = if chance(n * 5) > 0.5 { (low.0 + 0.05, 1f32) } else { (high.0 - 0.05, -1.) };
        for k in 0..4 {
            let a = side.0 + side.1 * k as f32 * 0.06;
            w.slab(b, (a, low.1 + 0.06, -0.03 - 0.012 * (k % 2) as f32), (a + side.1 * 0.055, high.1 - 0.06, -0.015), Paint(LEATHER, 0x3f5560, 1.));
        }
    }
    // Rungs between every other pair, up to the second row.
    for x in [9.64, 11.72, 13.8] {
        for k in 0..5 {
            let y = UP + 0.35 + 0.28 * k as f32;
            rod(b, V(x - 0.14, y, 0.93), V(x + 0.14, y, 0.93), 0.012, PLATE, 0x9a9c98);
        }
        for s in [-0.14, 0.14] {
            rod(b, V(x + s, UP + 0.1, 0.93), V(x + s, UP + 2.3, 0.93), 0.014, PLATE, 0x9a9c98);
        }
    }
}

/// Small things in the rooms that belong to no list.
fn rooms(b: &mut Builder) {
    // --- The diner ---
    // Beams under the ceiling, brown from smoke, and strips of paper with the prices.
    for x in [8., 9.6, 11.2] {
        b.slab(V(x - 0.07, 3.5, 11.25), V(x + 0.07, 3.7, 16.75), Paint(WOOD, 0x3a2a1e, 1.));
    }
    let w = north(16.75);
    // The rest of the menu hangs above the shelves (clutter.rs), the hood above the stove.
    w.taken(b, (7.7, 2.3), (11.3, 3.6));
    backstreet::hood(b);
    // The rods for the cloths above its doors.
    for (w, t) in [(west(6.62), 13.), (east(13.38), 15.), (north(11.12), 10.)] {
        w.rod(b, (t - 0.76, 2.47, 0.), (t + 0.76, 2.47, 0.), 0.012, 0x4a3a2a);
    }
    // Letter boxes and boards in the hallway, the advert in the lane, the menu.
    south(2.9).taken(b, (8.9, 5.), (12.4, 5.9));
    south(-4.).taken(b, (13., 0.9), (16.4, 2.8));
    // The upstairs hallway: conduits, letter boxes, a board with messages.
    let w = south(2.9);
    conduit(b, w, (8.4, 13.1), 6.95, &[10.4]);
    for i in 0..5 {
        for k in 0..2 {
            let (t, y) = (8.95 + 0.34 * i as f32, 5.1 + 0.3 * k as f32);
            w.slab(b, (t, y, 0.), (t + 0.31, y + 0.27, 0.2), Paint(PLATE, pick(&[0x5a5f58, 0x4a5355, 0x64584a], i + k * 2), 1.));
            w.slab(b, (t + 0.05, y + 0.18, 0.2), (t + 0.26, y + 0.205, 0.203), BLACK);
        }
    }
    // Two of them are full.
    for (t, y) in [(9.36, 5.27), (10.04, 5.57)] {
        w.slab(b, (t, y, 0.2), (t + 0.2, y + 0.03, 0.27), Paint(PLASTER, 0x9a9484, 1.));
    }
    w.slab(b, (11.2, 5.0, 0.), (12.3, 5.85, 0.025), Paint(WOOD, 0x4a3828, 1.));
    for i in 0..9 {
        let (t, y) = (11.27 + 0.32 * (i % 3) as f32 + 0.05 * chance(i), 5.06 + 0.25 * (i / 3) as f32 + 0.04 * chance(i + 20));
        w.slab(b, (t, y, 0.025), (t + 0.2, y + 0.17, 0.028), Paint(PLASTER, pick(&[0x9a9682, 0x8a9a94, 0x9a8a6a, 0x9a7468], i * 3), 1.));
        w.slab(b, (t + 0.09, y + 0.14, 0.028), (t + 0.11, y + 0.16, 0.036), RUST);
    }
    // The end of the sleepers: hooks, a towel, and the rules of the house.
    let w = east(13.8);
    w.slab(b, (-0.95, 5.3, 0.), (-0.35, 6.1, 0.012), Paint(PLASTER, 0x9a9a90, 0.8));
    w.paint(b, -0.65, 6.04, 0.014, "HOUSE RULES", 0.0075, 0x202830);
    for (k, line) in ["NO SHOES", "NO SMOKE", "NO CRYING", "OUT BY SIX"].iter().enumerate() {
        w.paint(b, -0.65, 5.88 - 0.14 * k as f32, 0.014, line, 0.0075, 0x2a3a48);
    }
    w.slab(b, (0., 5.75, 0.), (0.75, 5.8, 0.02), Paint(WOOD, 0x4a3828, 1.));
    for k in 0..4 {
        w.rod(b, (0.1 + 0.18 * k as f32, 5.77, 0.02), (0.1 + 0.18 * k as f32, 5.79, 0.07), 0.008, 0x9a9c98);
    }
    for (k, d) in [0.05, 0.062, 0.045, 0.058].into_iter().enumerate() {
        let t = 0.2 + 0.075 * k as f32;
        w.slab(b, (t, 5.05 + 0.01 * (k % 2) as f32, 0.022), (t + 0.077, 5.78, d), Paint(CARPET, 0x7a8484, 1. + CLOTH));
        w.slab(b, (t, 5.14, d), (t + 0.077, 5.19, d + 0.002), Paint(CARPET, 0x7a3a30, 1. + CLOTH));
    }
    // --- The clinic ---
    // The lamp above the chair: five eyes on an arm.
    let p = V(13.3, 2.3, -8.7);
    rod(b, V(p.0, 3.7, p.2), p + Y * 0.12, 0.025, PLATE, 0x9a9c98);
    rod(b, p, p + Y * 0.12, 0.34, PLATE, 0x8d9296);
    for k in 0..5 {
        let (s, c) = (k as f32 * 1.2566).sin_cos();
        let q = p + V(s * 0.2, -0.005, c * 0.2);
        rod(b, q - Y * 0.01, q, 0.065, GLOW, 0xd8f4f0);
    }
    // An eye chart, for the new eyes.
    let w = west(14.5);
    w.slab(b, (-6.3, 1.2, 0.), (-5.7, 2.3, 0.02), Paint(PLASTER, 0x9aa09a, 0.9));
    for (k, s) in ["N", "U L", "L V O", "S S O V", "R E M E M"].iter().enumerate() {
        let size = [0.03, 0.02, 0.014, 0.01, 0.007][k];
        w.paint(b, -6., 2.22 - 0.21 * k as f32, 0.022, s, size, 0x101414);
    }
    // --- The arcade: a grid over the drain in the floor, all along ---
    b.slab(V(7.6, 0.014, 4.5), V(20., 0.02, 4.72), Paint(TREAD, 0x3a3d3e, 1.));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_wires_over_the_lane_get_a_thick_shape_for_low_quality() {
        let mut b = Builder::new(&[]);
        fairy(&mut b, V(9.6, 3.62, 8.), V(17.6, 3.55, 13.4), 0.5, 15);
        let far = b.cells.keys().filter(|k| k.1 >= super::fittings::FAR - 1).count();
        assert!(far > 0, "or they are dashes from the other end of the lane");
        assert!(!b.far && !b.hair);
    }
}
