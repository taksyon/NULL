//! The light of the city: what shines between the towers, what it falls on, and how it
//! fills the air.
//!
//! A photograph of a city at night in the rain is mostly a picture of light on its way
//! through the air. So everything that shines out there is written down here once, screens
//! and signs as well as the lamps of the platform, and used three times:
//!
//! * On walls. How much of it arrives where never changes, so it is worked out at start-up:
//!   for the big fronts in a picture of their own (`Map`), for ledges, pipes and balconies in
//!   their corners. That gives every sign its pool of light on the wall behind it, and every
//!   front a gradient from the glow of the streets up into the dark.
//! * In the air. Each big sign has a halo of lit rain around it (`tell`, cityair.glsl), and
//!   a tower in front of that halo becomes a dark shape.
//! * In panes: the big screens are mirrored in the windows across from them.
use super::*;

extern "C" {
    fn glActiveTexture(unit: u32);
    fn glTexImage2D(
        k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8,
    );
    fn glUniform4fv(loc: i32, count: i32, data: *const [f32; 4]);
    fn glUniform4f(loc: i32, x: f32, y: f32, z: f32, w: f32);
}
/// Texture unit and texture name of the light on the fronts.
pub(super) const UNIT: u32 = slots::CITYGLOW.unit;
const PICTURE: u32 = slots::CITYGLOW.name;
/// So many halos fit into the shader (cityair.glsl).
const HALOS: usize = 14;
/// Light of the streets on a wall that hangs over them, and how high they lie.
const STREETS: V = V(0.82, 0.375, 0.147);
const GROUND: f32 = -58.;
/// The same streets as a glow in the air.
const MIST: V = V(0.0089, 0.0042, 0.0020);

/// Something that shines.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shine {
    pub p: V,
    /// Colour times strength, linear.
    pub light: V,
    /// About half its size in metres. Closer than that it does not get any brighter.
    pub wide: f32,
    /// A screen shines to one side only. O: to all sides.
    pub out: V,
    /// How strong its halo is. 0 for small things, there is no room for all of them.
    pub halo: f32,
}

/// Everything that shines, sorted so that whoever is lit finds the few that matter quickly.
pub(super) struct Glow {
    shines: Vec<Shine>,
    near: HashMap<[i32; 3], Vec<u32>>,
}
/// Size of a box in that order, in metres.
const BOX: f32 = 12.;
/// Less light than this is not worth adding up.
const FAINT: f32 = 0.0016;

fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

impl Glow {
    pub fn new(shines: Vec<Shine>) -> Self {
        let mut near: HashMap<[i32; 3], Vec<u32>> = HashMap::new();
        for (i, s) in shines.iter().enumerate() {
            let reach = (s.light.0.max(s.light.1).max(s.light.2) / FAINT).sqrt().min(90.);
            let span = |x: f32| ((x - reach) / BOX).floor() as i32..=((x + reach) / BOX).floor() as i32;
            for x in span(s.p.0) {
                for y in span(s.p.1) {
                    for z in span(s.p.2) {
                        let mid = V(x as f32 + 0.5, y as f32 + 0.5, z as f32 + 0.5) * BOX;
                        if (mid - s.p).len() < reach + BOX * 0.87 {
                            near.entry([x, y, z]).or_default().push(i as u32);
                        }
                    }
                }
            }
        }
        Self { shines, near }
    }
    /// What arrives at a place on a surface that faces `n`: what a white one would send on.
    pub fn at(&self, p: V, n: V) -> V {
        // The sky. Between the towers there is less of it than above them. Its two halves
        // have the colours of nightAir in haze.glsl.
        let open = 0.34 + 0.66 * smooth(-45., 75., p.1);
        let up = 0.36 + 0.64 * (0.5 + 0.5 * n.1);
        let east = 0.5 + 0.5 * (n.0 * 0.94 - n.2 * 0.34);
        let sky = V(0.060, 0.037, 0.054) * (1. - east) + V(0.030, 0.052, 0.066) * east;
        let mut sum = sky * (open * up);
        // The streets, from below.
        let low = (-(p.1 - GROUND) / 21.).exp().min(1.9);
        sum = sum + STREETS * (low * (0.60 - 0.40 * n.1));
        let key = [p.0, p.1, p.2].map(|x| (x / BOX).floor() as i32);
        for s in self.near.get(&key).into_iter().flatten().map(|i| &self.shines[*i as usize]) {
            let to = s.p - p;
            let far2 = to.dot(to);
            let far = far2.sqrt().max(0.05);
            // Nothing is so flat and dry that light from the side leaves no trace.
            let facing = (to.dot(n) / far + 0.10).max(0.) / 1.10;
            let side = if s.out == O { 1. } else { (-to.dot(s.out) / far).max(0.) };
            sum = sum + s.light * (facing * side / (far2 + s.wide * s.wide));
        }
        sum
    }
    /// The same for many places at once, spread over the cores of the processor.
    pub fn many(&self, places: &[(V, V)]) -> Vec<V> {
        let cores = std::thread::available_parallelism().map_or(4, |n| n.get()).min(16);
        let share = places.len().div_ceil(cores).max(1);
        std::thread::scope(|all| {
            let parts: Vec<_> = places
                .chunks(share)
                .map(|some| all.spawn(move || some.iter().map(|(p, n)| self.at(*p, *n)).collect::<Vec<_>>()))
                .collect();
            parts.into_iter().flat_map(|t| t.join().unwrap()).collect()
        })
    }
    /// Tell a program about the halos and the light of the streets. They never change.
    pub unsafe fn tell(&self, program: u32) {
        glUseProgram(program);
        let find = |name: &[u8]| glGetUniformLocation(program, name.as_ptr());
        let mut big: Vec<&Shine> = self.shines.iter().filter(|s| s.halo > 0.).collect();
        // The screens come first: panes mirror those.
        big.sort_by(|a, b| (b.out != O).cmp(&(a.out != O)).then(b.halo.total_cmp(&a.halo)));
        assert!(big.len() <= HALOS, "{} halos, but only room for {HALOS}", big.len());
        let (mut at, mut tint) = ([[0., -900., 0., 100.]; HALOS], [[0.; 4]; HALOS]);
        for (i, s) in big.iter().enumerate() {
            // The halo of a screen hangs in front of it.
            let p = s.p + s.out * (s.wide * 0.35);
            at[i] = [p.0, p.1, p.2, (s.wide * 0.75).powi(2).max(4.)];
            let c = s.light * s.halo;
            tint[i] = [c.0, c.1, c.2, (s.out != O) as u8 as f32];
        }
        glUniform4fv(find(b"glowAt\0"), HALOS as i32, at.as_ptr());
        glUniform4fv(find(b"glowTint\0"), HALOS as i32, tint.as_ptr());
        glUniform4f(find(b"streets\0"), MIST.0, MIST.1, MIST.2, GROUND);
    }
}

/// A flat piece of a front with its own place on the map of light.
#[derive(Clone, Copy)]
pub(super) struct Plot {
    /// Lower left corner, the way to the right and up, and where it faces.
    pub from: V,
    pub right: V,
    pub up: V,
    pub out: V,
    /// Metres between two samples.
    pub step: f32,
}
/// The light on all fronts: one picture, in which every front has a rectangle.
pub(super) struct Map {
    pub wide: usize,
    pub tall: usize,
    pub light: Vec<[f32; 4]>,
    /// For every plot: left, bottom, right, top, as parts of the whole.
    pub places: Vec<[f32; 4]>,
}
impl Map {
    /// Lay the plots out in rows and work out the light on them.
    pub fn new(plots: &[Plot], glow: &Glow) -> Self {
        const WIDE: usize = 1024;
        let size = |p: &Plot| {
            let n = |v: V| ((v.len() / p.step).ceil() as usize + 1).clamp(2, WIDE);
            (n(p.right), n(p.up))
        };
        let mut order: Vec<usize> = (0..plots.len()).collect();
        order.sort_by_key(|i| std::cmp::Reverse(size(&plots[*i]).1));
        let mut corner = vec![(0, 0); plots.len()];
        // The first texel belongs to whoever has no place: a little light from everywhere.
        let (mut x, mut y, mut high) = (1, 0, 1);
        for i in order {
            let (w, h) = size(&plots[i]);
            if x + w > WIDE {
                (x, y, high) = (0, y + high, 0);
            }
            corner[i] = (x, y);
            x += w;
            high = high.max(h);
        }
        let tall = (y + high).next_power_of_two();
        assert!(tall <= 1024, "the map of light is too small for {} fronts", plots.len());
        let mut light = vec![[0.03, 0.03, 0.04, 1.]; WIDE * tall];
        let mut spots = Vec::new();
        let mut wanted = Vec::new();
        for (p, (x, y)) in plots.iter().zip(&corner) {
            let (w, h) = size(p);
            for j in 0..h {
                for i in 0..w {
                    let at = p.from + p.right * (i as f32 / (w - 1) as f32) + p.up * (j as f32 / (h - 1) as f32);
                    wanted.push((at + p.out * 0.02, p.out));
                    spots.push((y + j) * WIDE + x + i);
                }
            }
        }
        for (spot, c) in spots.into_iter().zip(glow.many(&wanted)) {
            light[spot] = [c.0, c.1, c.2, 1.];
        }
        let places = plots
            .iter()
            .zip(&corner)
            .map(|(p, (x, y))| {
                let (w, h) = size(p);
                let part = |a: usize, all: usize| (a as f32 + 0.5) / all as f32;
                [part(*x, WIDE), part(*y, tall), part(x + w - 1, WIDE), part(y + h - 1, tall)]
            })
            .collect();
        Self { wide: WIDE, tall, light, places }
    }
    pub unsafe fn upload(&self) {
        glActiveTexture(33984 + UNIT);
        glBindTexture(3553, PICTURE);
        // Numbers with half the digits: light has no upper end that bytes could be shared up to.
        glTexImage2D(3553, 0, 0x881a, self.wide as i32, self.tall as i32, 0, 6408, 0x1406, self.light.as_ptr().cast());
        for (key, value) in [(10241, 9729), (10240, 9729), (10242, 33071), (10243, 33071)] {
            glTexParameteri(3553, key, value);
        }
        glActiveTexture(33984);
        assert_eq!(glGetError(), 0, "the light on the towers failed to upload");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lamp(p: V) -> Shine {
        Shine { p, light: V(4., 2., 1.), wide: 0.5, out: O, halo: 0. }
    }
    #[test]
    fn a_sign_leaves_a_pool_of_light_on_the_wall_behind_it() {
        let glow = Glow::new(vec![lamp(V(0., 10., 1.2))]);
        let dark = Glow::new(vec![]);
        let gain = |x: f32| glow.at(V(x, 10., 0.), Z).0 - dark.at(V(x, 10., 0.), Z).0;
        assert!(gain(0.) > 1. && gain(2.) < gain(0.) * 0.35 && gain(8.) < 0.02, "{} {} {}", gain(0.), gain(2.), gain(8.));
        // The other side of the wall stays dark.
        let behind = glow.at(V(0., 10., 0.), Z * -1.).0 - dark.at(V(0., 10., 0.), Z * -1.).0;
        assert!(behind < 0.01, "{behind}");
    }
    #[test]
    fn a_screen_shines_to_its_front_only() {
        let glow = Glow::new(vec![Shine { out: Z, ..lamp(O) }]);
        let dark = Glow::new(vec![]);
        let gain = |p: V, n: V| glow.at(p, n).0 - dark.at(p, n).0;
        assert!(gain(Z * 4., Z * -1.) > 0.2 && gain(Z * -4., Z) == 0.);
    }
    #[test]
    fn fronts_are_lit_from_the_streets_below() {
        let glow = Glow::new(vec![]);
        let (low, high) = (glow.at(V(0., -50., 0.), X), glow.at(V(0., 40., 0.), X));
        assert!(low.0 > high.0 * 5. && low.0 > low.2 * 2., "{low:?} {high:?}");
    }
    #[test]
    fn every_front_gets_a_place_of_its_own() {
        let plot = |i: f32| Plot { from: V(i * 40., 0., 0.), right: X * (9. + i), up: Y * (60. - 3. * i), out: Z, step: 1. };
        let plots: Vec<_> = (0..14).map(|i| plot(i as f32)).collect();
        let map = Map::new(&plots, &Glow::new(vec![]));
        let lies = |a: &[f32; 4]| a[0] < a[2] && a[1] < a[3] && a[2] < 1. && a[3] < 1.;
        for (i, a) in map.places.iter().enumerate() {
            assert!(lies(a), "{a:?}");
            for b in &map.places[..i] {
                assert!(a[2] < b[0] || b[2] < a[0] || a[3] < b[1] || b[3] < a[1], "{a:?} and {b:?}");
            }
        }
    }
}
