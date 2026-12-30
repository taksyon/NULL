//! Contact shadows: the small dark places where something touches the floor.
//!
//! Lamps draw real shadows (shades.rs), and so does the moon. But right where a boot
//! stands no light gets in from the side either, and without that dark seam everybody
//! would seem to float. Every boot gets an oval of its own: narrow and dark while the
//! sole is down, wider and weaker the higher it is lifted, heel and toe each on its
//! own. Whoever lies down gets one under each part of the body that is close to the
//! floor. Crates get a square one, machines and barrels a round one.
//!
//! The shapes come from the same rods as the shadows of the lamps, so they follow the
//! real pose. A player who is a hologram has none.
use super::*;
use shades::{End, Rod};

/// The program that draws the soft shapes. See contact.frag.
pub(super) struct Contact {
    program: u32,
}

/// One soft shape on the floor: a bar with a soft rim, which can differ at its two ends.
#[derive(Clone, Copy, Debug)]
struct Blob {
    mid: V,
    /// The direction of the bar, half its length and half its width.
    along: V,
    half: (f32, f32),
    /// How far the soft rim reaches, and how dark it is, at both ends.
    soft: [f32; 2],
    dark: [f32; 2],
}

/// Rods this high above the floor no longer darken it.
const HIGH: f32 = 0.55;
/// The two rods of the feet in the list of a body, see `rods` in actor.rs.
const FEET: std::ops::Range<usize> = 7..9;

impl Contact {
    pub unsafe fn load() -> Self {
        let vertex = "#version 120\nvarying vec4 at;varying vec3 shape;varying vec2 dark;\n\
            void main(){at=gl_MultiTexCoord0;shape=gl_Normal;dark=vec2(gl_Color.a,gl_Color.r);gl_Position=ftransform();}";
        Self { program: compile(vertex, include_str!("contact.frag")) }
    }

    /// Darken the floor. After floors and walls, before the people. `machines` are the
    /// people without a body of rods, too.
    pub unsafe fn draw(&self, stream: &mut geometry::Stream, legacy: bool, g: &Game, camera: &hall::Camera, simple: bool) {
        let mut all = Vec::new();
        shades::bodies(|rods, left| {
            // Nobody sees such a thing from far away or behind the camera.
            let Some(r) = rods.first() else { return };
            let left = left.min((34. - camera.away(r[0].0)) / 9.);
            if left > 0. && camera.sees(r[0].0 - Y * 0.5, 1.6) {
                all.extend(under(g, rods, left));
            }
        });
        // Looking for the floor takes longer than looking whether anybody would see it.
        let near = |p: V| camera.sees(p, 2.4);
        let round = |p: V, r: f32| near(p).then(|| blob(g, p, X, (r * 0.35, r * 0.35), r * 0.75, 0.85))?;
        all.extend(g.boxes.iter().filter(|b| near(b.p)).filter_map(|b| blob(g, b.p, X, (BOX.0, BOX.2), 0.22, 0.95)));
        all.extend(g.guards.iter().filter(|a| simple || !stage::is_person(a)).filter_map(|a| round(a.b.p, 0.42)));
        all.extend(PROPS.iter().filter_map(|(kind, p)| round(*p, kind.half().0 * 1.5)));
        let batch = &mut stream.batch;
        for b in all.iter().filter(|b| camera.sees(b.mid, 1.8)) {
            // From afar the floor and the shape on it are too close to tell apart.
            let mid = b.mid + Y * (0.010 + 0.0012 * (b.mid - camera.eye).len());
            let across = V(-b.along.2, 0., b.along.0);
            batch.normal(b.soft[0], b.soft[1], b.half.1);
            batch.color((b.dark[1].clamp(0., 1.) * 255.) as u32 * 0x10000, b.dark[0]);
            let far = b.soft[0].max(b.soft[1]);
            let (x, y) = (b.half.0 + far, b.half.1 + far);
            for (s, t) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                batch.tag([s * x, t * y, b.half.0, 0.]);
                batch.vertex(mid + b.along * (s * x) + across * (t * y));
            }
        }
        batch.tex(0., 0., 0.);
        glEnable(3042);
        glBlendFunc(770, 771);
        glDepthMask(0);
        glUseProgram(self.program);
        stream.flush(legacy);
        glUseProgram(0);
        glDepthMask(1);
        glDisable(3042);
    }
}

/// Height of whatever is below a point: floor, stairs or a crate.
fn floor(g: &Game, p: V) -> Option<f32> {
    floor_of(g, &g.w, p)
}
const REACH: f32 = 0.95;
/// The same, if it is already known which solids could be there.
fn floor_of(g: &Game, solids: &[Block], p: V) -> Option<f32> {
    let from = p + Y * 0.12;
    let crate_ = |b: &Body| {
        let top = b.p.1 + 2. * BOX.1;
        let on = (b.p.0 - p.0).abs() < BOX.0 && (b.p.2 - p.2).abs() < BOX.2 && top < from.1;
        on.then_some(top)
    };
    let solid = Some(from.1 - below(solids, from, REACH)).filter(|y| *y > from.1 - REACH);
    g.boxes.iter().filter_map(crate_).chain(solid).reduce(f32::max)
}

/// How dark such places are here. Under a roof the lamps draw most of it already.
fn gloom(g: &Game, p: V) -> f32 {
    if g.zone_at(p + Y).is_some_and(|z| z.open < 0.5) { 0.62 } else { 1. }
}

/// A shape for something that simply stands on the floor.
fn blob(g: &Game, p: V, along: V, half: (f32, f32), soft: f32, dark: f32) -> Option<Blob> {
    let y = floor(g, p)?;
    let dark = dark * gloom(g, p) * (1. - (p.1 - y) / 0.9).clamp(0., 1.);
    (dark > 0.01).then_some(Blob { mid: V(p.0, y, p.2), along, half, soft: [soft; 2], dark: [dark; 2] })
}

/// The shape under one rod, both ends of which hang `up` above the floor at `y`.
fn bar(rod: &Rod, y: f32, up: [f32; 2], wide: f32, soft: f32, dark: f32) -> Blob {
    let [(a, _), (b, _)] = *rod;
    let flat = (b - a).flat();
    let along = if flat.len() > 0.01 { flat.unit() } else { X };
    let mid = (a + b) * 0.5;
    Blob {
        mid: V(mid.0, y, mid.2),
        along,
        half: (flat.len() * 0.5, wide),
        // What is lifted throws a wider and weaker shadow, like everything.
        soft: up.map(|h| soft + 0.75 * h),
        dark: up.map(|h| dark / (1. + (h / 0.07).powi(2))),
    }
}

/// Everything under one body.
fn under(g: &Game, rods: &[Rod], left: f32) -> Vec<Blob> {
    let mut out = Vec::new();
    let Some(first) = rods.first() else { return out };
    let dark = left * gloom(g, first[0].0);
    // A body asks for the floor two dozen times, and the place has thousands of solids. So
    // look once for those around it.
    let (mut low, mut high) = (first[0].0, first[0].0);
    for (p, _) in rods.iter().flatten() {
        low = V(low.0.min(p.0), low.1.min(p.1), low.2.min(p.2));
        high = V(high.0.max(p.0), high.1.max(p.1), high.2.max(p.2));
    }
    // From the floor below the hips it looks down once more, see `whole`.
    let (low, high) = (low - V(0.5, 2. * REACH + 0.3, 0.5), high + V(0.5, 0.5, 0.5));
    let beside = |p: f32, h: f32, low: f32, high: f32| p + h >= low && p - h <= high;
    let near = |b: &&Block| {
        beside(b.p.0, b.h.0, low.0, high.0) && beside(b.p.1, b.h.1, low.1, high.1) && beside(b.p.2, b.h.2, low.2, high.2)
    };
    let around: Vec<Block> = g.w.iter().filter(near).copied().collect();
    let raise = |(p, r): End, y: f32| (p.1 - r.abs() - y).max(0.);
    for (i, rod) in rods.iter().enumerate() {
        let foot = FEET.contains(&i);
        let low = if rod[0].0 .1 < rod[1].0 .1 { rod[0] } else { rod[1] };
        let Some(y) = floor_of(g, &around, if foot { (rod[0].0 + rod[1].0) * 0.5 } else { low.0 }) else { continue };
        if foot {
            // From the heel, a little behind the ankle, to the tip of the boot.
            let [(ankle, r), (toe, s)] = *rod;
            let way = (toe - ankle).flat().unit();
            let sole = [(ankle - way * 0.035, r), (toe - way * 0.01, s)];
            // The ankle is higher than the toes in a boot that stands flat.
            let up = [(raise(sole[0], y) - 0.03).max(0.), raise(sole[1], y)];
            out.push(bar(&sole, y, up, 0.028, 0.062, 0.86 * dark));
        } else if raise(low, y) < HIGH {
            let up = [raise(rod[0], y), raise(rod[1], y)];
            let r = rod[0].1.abs().max(rod[1].1.abs());
            // Shins stand on boots, which have a shadow already.
            let upright = (rod[0].0 .1 - rod[1].0 .1).abs() > (rod[0].0 - rod[1].0).flat().len();
            out.push(bar(rod, y, up, r * 0.5, r * 0.8 + 0.05, if upright { 0.22 } else { 0.62 } * dark));
        }
    }
    // The whole body keeps a little of the sky away from the floor between its feet.
    if let Some([a, b]) = rods.get(FEET).and_then(|f| <&[Rod; 2]>::try_from(f).ok()) {
        let ends = [(a[0].0, 0.), (b[0].0, 0.)];
        let mid = (ends[0].0 + ends[1].0 + first[0].0 * 2.) * 0.25;
        if let Some(y) = floor_of(g, &around, V(mid.0, ends[0].0 .1.min(ends[1].0 .1), mid.2)) {
            let hips = first[0].0 .1 - y;
            // At an edge it would hang in the air.
            let whole = [X, X * -1., Z, Z * -1.].iter().all(|d| {
                floor_of(g, &around, V(mid.0, y, mid.2) + *d * 0.34).is_some_and(|at| (at - y).abs() < 0.02)
            });
            if whole && hips > 0.25 {
                let mut wide = bar(&ends, y, [0.; 2], 0.04, 0.46, 0.17 * dark * (1.6 - hips).clamp(0.4, 1.));
                wide.mid = V(mid.0, y, mid.2);
                out.push(wide);
            }
        }
    }
    out.retain(|b| b.dark[0].max(b.dark[1]) > 0.012);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A body that stands at `p` with the right foot lifted by `up`.
    fn body(p: V, up: f32) -> Vec<Rod> {
        let mut rods = vec![[(p + Y, 0.15), (p + Y * 1.4, 0.16)]; 7];
        for (s, h) in [(-0.1, 0.), (0.1, up)] {
            rods.push([(p + V(s, 0.075 + h, 0.), 0.045), (p + V(s, 0.036 + h, 0.2), 0.036)]);
        }
        rods
    }

    #[test]
    fn every_boot_has_its_own_shadow() {
        let mut g = Game::new();
        g.boxes.clear();
        let p = V(0., 0., 14.);
        let two = under(&g, &body(p, 0.), 1.);
        assert_eq!(two.len(), 3, "{two:?}");
        for b in &two[..2] {
            assert!(b.dark[0] > 0.7 && b.half.0 + b.soft[0] < 0.21 && b.half.1 + b.soft[0] < 0.1, "{b:?}");
            assert!(b.along.2.abs() > 0.99 && (b.mid.0.abs() - 0.1).abs() < 0.01);
        }
        // The wide one is barely there, or it would look like a circle again.
        assert!(two[2].dark[0] < 0.2);
        // A lifted boot: wider and weaker, then nothing.
        let step = under(&g, &body(p, 0.12), 1.);
        assert!(step[1].dark[0] < two[1].dark[0] * 0.4 && step[1].soft[0] > two[1].soft[0] + 0.08);
        assert_eq!(under(&g, &body(p, 0.8), 1.).len(), 2);
        // In the air nobody touches anything, and a hologram does not either.
        assert!(under(&g, &body(p + Y * 3., 0.), 1.).is_empty());
        assert!(under(&g, &body(p, 0.), 0.).is_empty());
    }

    /// On a crate the shadow lies on its lid.
    #[test]
    fn shadows_lie_on_crates() {
        let mut g = Game::new();
        g.boxes.truncate(1);
        g.boxes[0].p = V(0., 0., 14.);
        let y = floor(&g, V(0.1, 1.1, 14.)).unwrap();
        assert!((y - 1.1).abs() < 0.001, "{y}");
        assert!(floor(&g, V(0.8, 0., 14.)).unwrap().abs() < 0.02);
    }
}
