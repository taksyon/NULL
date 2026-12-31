//! Falling rain, as a camera sees it.
//!
//! In the dark one hears rain, but hardly sees it. A drop is a tiny lens: it shows whatever
//! is behind it, small and upside down. So it only lights up in front of a lamp, a sign or a
//! screen, and that is what rain.vert works out for each of some ten thousand streaks. What
//! falls between the towers far away is part of the air there (`veil` in cityair.glsl).
//!
//! Where it hits the deck, the roofs, crates and railings, small crowns jump up. Their places
//! are looked up once, by dropping a line from the sky on thousands of spots.
//!
//! All of it follows from the clock. Nothing is remembered, and no rule asks about it.
use super::*;

extern "C" {
    fn glActiveTexture(unit: u32);
    fn glTexImage2D(k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8);
    fn glUniform1f(loc: i32, x: f32);
    fn glUniform4f(loc: i32, x: f32, y: f32, z: f32, w: f32);
    fn glUniform4fv(loc: i32, count: i32, data: *const [f32; 4]);
    fn glUniform3fv(loc: i32, count: i32, data: *const [f32; 3]);
}
/// Texture unit and texture name of the picture of all roofs.
const UNIT: u32 = slots::ROOFS.unit;
const PICTURE: u32 = slots::ROOFS.name;
/// Lamps that shine on the drops around the camera, as in rain.vert.
const LAMPS: usize = 14;
/// Drops next to the camera, and further out. Of those each stands for several.
const NEAR: i32 = 5200;
const FAR: i32 = 8200;
/// The ground on which rain can meet a roof: west, north, width, depth. The rest is towers.
const LOT: [f32; 4] = [-40., -76., 108., 104.];
/// Metres between two places of the picture of roofs.
const STEP: f32 = 0.4;
/// Where splashes are drawn as one, and how far away they can still be seen.
const PATCH: f32 = 9.;
const SPLASH: f32 = 14.;

pub(super) struct Downpour {
    program: u32,
    drops: Mesh,
    splashes: geometry::Depot,
    /// The boxes around the patches of splashes.
    patches: Vec<(V, V)>,
}

/// Everything rain cannot fall through.
fn covers(l: &Level) -> Vec<&Block> {
    // Thin things like rails and poles do not stop it.
    l.w.iter().skip(1).filter(|b| b.h.0.min(b.h.2) >= 0.2 && b.kind.floor()).collect()
}
/// How high the highest cover is over every spot of the lot, -60 where there is none.
fn roofs(l: &Level) -> (usize, usize, Vec<f32>) {
    let (w, h) = ((LOT[2] / STEP) as usize, (LOT[3] / STEP) as usize);
    let mut map = vec![-60f32; w * h];
    for b in covers(l) {
        let span = |p: f32, r: f32, low: f32, n: usize| {
            let at = |x: f32| ((x - low) / STEP - 0.5).ceil().clamp(0., n as f32) as usize;
            at(p - r)..at(p + r)
        };
        for z in span(b.p.2, b.h.2, LOT[1], h) {
            for x in span(b.p.0, b.h.0, LOT[0], w) {
                let top = &mut map[z * w + x];
                *top = top.max(b.top());
            }
        }
    }
    // The street itself.
    let [west, east, north, south] = crate::outskirts::DECK_EDGE;
    for z in 0..h {
        for x in 0..w {
            let (px, pz) = (LOT[0] + (x as f32 + 0.5) * STEP, LOT[1] + (z as f32 + 0.5) * STEP);
            if px > west && px < east && pz > north && pz < south {
                map[z * w + x] = map[z * w + x].max(0.);
            }
        }
    }
    (w, h, map)
}

impl Downpour {
    pub unsafe fn load(legacy: bool) -> Self {
        let program = compile(&lit(include_str!("rain.vert")), include_str!("rain.frag"));
        glUseProgram(program);
        surface::sampler(program, "roofs", UNIT as i32);
        let find = |name: &[u8]| glGetUniformLocation(program, name.as_ptr());
        glUniform4f(find(b"lot\0"), LOT[0], LOT[1], LOT[2], LOT[3]);
        glUseProgram(0);
        let (w, h, map) = roofs(level());
        glActiveTexture(33984 + UNIT);
        glBindTexture(3553, PICTURE);
        let rows: Vec<[f32; 4]> = map.iter().map(|y| [*y, 0., 0., 1.]).collect();
        glTexImage2D(3553, 0, 0x881a, w as i32, h as i32, 0, 6408, 0x1406, rows.as_ptr().cast());
        for (key, value) in [(10241, 9728), (10240, 9728), (10242, 33071), (10243, 33071)] {
            glTexParameteri(3553, key, value);
        }
        glActiveTexture(33984);
        let drops = Mesh::build(legacy, |b| {
            for i in 0..NEAR + FAR {
                let r = |k: i32| skyline::chance(i * 7 + k);
                b.tag([(i >= NEAR) as u8 as f32, r(3), 0., 0.]);
                for (x, y) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                    b.normal(x, y, 0.);
                    b.vertex(V(r(0), r(1), r(2)));
                }
            }
        });
        // Places for the crowns.
        let mut crowns = Batch::default();
        let solids: Vec<&Block> = level().w.iter().skip(1).filter(|b| b.kind != Kind::City && b.kind != Kind::Glass).collect();
        let mut near: HashMap<(i32, i32), Vec<&Block>> = HashMap::new();
        for b in &solids {
            let span = |p: f32, h: f32| ((p - h) / 4.).floor() as i32..=((p + h) / 4.).floor() as i32;
            for x in span(b.p.0, b.h.0) {
                for z in span(b.p.2, b.h.2) {
                    near.entry((x, z)).or_default().push(b);
                }
            }
        }
        for i in 0..34000 {
            let r = |k: i32| skyline::chance(i * 5 + k + 900000);
            let (x, z) = (LOT[0] + LOT[2] * r(0), LOT[1] + LOT[3] * r(1));
            let key = ((x / 4.).floor() as i32, (z / 4.).floor() as i32);
            let over = near.get(&key).into_iter().flatten().filter(|b| (b.p.0 - x).abs() < b.h.0 && (b.p.2 - z).abs() < b.h.2);
            let Some(top) = over.map(|b| b.top()).max_by(f32::total_cmp) else { continue };
            if top < -0.5 {
                continue;
            }
            crowns.tag([2., r(2), 0., 0.]);
            for (u, v) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                crowns.normal(u, v, 0.);
                crowns.vertex(V(x, top, z));
            }
        }
        let mut splashes = geometry::Depot::new(legacy, false);
        let mut patches = Vec::new();
        for part in crowns.split(PATCH) {
            patches.push(part.bounds());
            splashes.add(part);
        }
        splashes.finish();
        assert_eq!(glGetError(), 0, "the rain failed to load");
        Self { program, drops, splashes, patches }
    }
    pub fn program(&self) -> u32 {
        self.program
    }
    /// Draw it around the camera. `tall`: height of the picture in pixels. `plain`: LOW quality.
    pub unsafe fn draw(&self, g: &Game, camera: &hall::Camera, tall: i32, plain: bool) {
        let eye = camera.eye;
        // Down in the station it is dry.
        if eye.1 < -3. {
            return;
        }
        let (right, up) = (camera.right, camera.up());
        glUseProgram(self.program);
        let find = |name: &[u8]| glGetUniformLocation(self.program, name.as_ptr());
        glUniform3f(find(b"eye\0"), eye.0, eye.1, eye.2);
        glUniform3f(find(b"weather\0"), g.clock, closer::power(), 0.);
        glUniform3f(find(b"right\0"), right.0, right.1, right.2);
        glUniform3f(find(b"up\0"), up.0, up.1, up.2);
        glUniform3f(find(b"quality\0"), !plain as u8 as f32, 0., 0.);
        glUniform1f(find(b"sharp\0"), tall as f32 / (2. * camera.tall));
        let lamps = lamps_around(g, camera);
        let (mut at, mut tint) = ([[0f32; 4]; LAMPS], [[0f32; 4]; LAMPS]);
        let (mut low, mut high) = ([[0f32; 3]; LAMPS], [[0f32; 3]; LAMPS]);
        for (n, (i, c)) in lamps.iter().enumerate() {
            let l = &lamps::drawn()[*i];
            at[n] = [l.p.0, l.p.1, l.p.2, l.reach];
            tint[n] = [c.0, c.1, c.2, !matches!(l.form, Form::Bulb | Form::Glow) as u8 as f32];
            low[n] = [l.min.0, l.min.1, l.min.2];
            high[n] = [l.max.0, l.max.1, l.max.2];
        }
        glUniform4fv(find(b"lampAt\0"), LAMPS as i32, at.as_ptr());
        glUniform4fv(find(b"lampTint\0"), LAMPS as i32, tint.as_ptr());
        glUniform3fv(find(b"lampLow\0"), LAMPS as i32, low.as_ptr());
        glUniform3fv(find(b"lampHigh\0"), LAMPS as i32, high.as_ptr());
        glEnable(2929);
        glEnable(3042);
        glBlendFunc(1, 771);
        // Nothing hides behind rain, not even from the gloom in corners (nooks.frag).
        glDepthMask(0);
        self.drops.draw();
        let near = |(low, high): &(V, V)| lamps::gap(eye, *low, *high) < SPLASH && camera.sees((*low + *high) * 0.5, (*high - *low).len() * 0.5);
        let list: Vec<usize> = (0..self.patches.len()).filter(|i| near(&self.patches[*i])).collect();
        self.splashes.open(geometry::Form::Full);
        self.splashes.draw_all(&list);
        self.splashes.close();
        glDepthMask(1);
        glBlendFunc(770, 771);
    }
}
/// The lamps that matter most for the drops in view, and how bright each is right now.
fn lamps_around(g: &Game, camera: &hall::Camera) -> Vec<(usize, V)> {
    let mut all: Vec<(f32, usize, V)> = (level().lamps.iter().enumerate())
        .filter(|(_, l)| (l.p - camera.eye).len() < 34. + l.reach)
        .filter(|(i, _)| g.lit(*i))
        .map(|(i, l)| {
            // As in lamps.rs, where 17 is a lamp of power 1 right next to it.
            let c = lamps::linear(l.color) * (l.power * 17. * l.stutter(g.clock));
            let far = (l.p - camera.eye).len();
            let ahead = if camera.sees(l.p, 5.) { 1. } else { 0.2 };
            (c.0.max(c.1).max(c.2) * ahead / (6. + far * far), i, c)
        })
        .collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all.into_iter().take(LAMPS).map(|(_, i, c)| (i, c)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cover(map: &(usize, usize, Vec<f32>), p: V) -> f32 {
        let (w, _, m) = map;
        m[((p.2 - LOT[1]) / STEP) as usize * w + ((p.0 - LOT[0]) / STEP) as usize]
    }
    #[test]
    fn it_rains_on_the_street_but_not_in_the_lobby() {
        let map = roofs(level());
        assert_eq!(cover(&map, V(0., 0., 12.)), 0.);
        assert!(cover(&map, V(0., 0., -50.)) > 20., "the headquarters have no roof");
        // Beside the deck it falls down to the old city.
        assert_eq!(cover(&map, V(-36., 0., 20.)), -60.);
    }
}
