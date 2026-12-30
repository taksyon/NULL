//! Light that hangs in the air: the haze around every lamp.
//!
//! Smoke, damp and fine rain send a little of a lamp's light to the eye before it ever
//! reaches a wall. That is the glow around a street lamp at night and the soft fan below
//! a lamp in a dusty hall. It has no surface and no edge, so nothing is built for it.
//! Instead murk.frag follows the line of sight through the air around each lamp and adds
//! up what gets scattered there.
//!
//! Light gets weaker with the square of the distance, so nearly everything happens where
//! the line of sight passes closest to the lamp. The few places where the shader looks are
//! spread evenly over the angle seen from the lamp and not over the distance: that alone
//! gives the exact answer for a small lamp in even smoke, and leaves the shader to find out
//! what is not even: the shade around the lamp, the smoke, and what stands in the way.
//!
//! What stands in the way is known from the start, because lamps and walls do not move. For
//! every lamp a small picture (`map`) keeps how far one can see from it in each direction. So
//! a table has a dark space below it in the haze as well, and no light hangs behind a wall.
//!
//! Haze is soft, so it is worked out at half size, like the gloom in corners (post.rs),
//! and air.frag lays it over the picture.
use super::*;

extern "C" {
    fn glGenFramebuffers(n: i32, ids: *mut u32);
    fn glBindFramebuffer(t: u32, id: u32);
    fn glFramebufferTexture2D(t: u32, at: u32, kind: u32, tex: u32, level: i32);
    fn glCheckFramebufferStatus(t: u32) -> u32;
    fn glTexImage2D(
        k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8,
    );
    fn glTexImage3D(
        k: u32, l: i32, f: i32, w: i32, h: i32, d: i32, b: i32, format: u32, ty: u32, data: *const u8,
    );
    fn glActiveTexture(unit: u32);
    fn glPixelStorei(name: u32, value: i32);
    fn glUniform4fv(loc: i32, count: i32, data: *const [f32; 4]);
    fn glUniform1f(loc: i32, x: f32);
}
const FBO: u32 = 0x8d40;
const COLOR: u32 = 0x8ce0;
const VOLUME: u32 = 0x806f;
/// Fixed texture names, like the other textures of the renderer: the haze, the same
/// halfway through calming it, the maps of all lamps, and the smoke.
const HAZE: u32 = slots::MURK.name;
const MAPS: u32 = HAZE + 2;
const SMOKE: u32 = HAZE + 3;
/// Texture units: maps, smoke, and the finished haze for air.frag.
const MAPS_UNIT: u32 = slots::MURK.unit;
const SMOKE_UNIT: u32 = MAPS_UNIT + 1;
pub(super) const UNIT: u32 = MAPS_UNIT + 2;
/// Most lamps with haze in one picture. Also in murk.vert.
const MOST: usize = 40;
/// Width of one lamp's map in texels, and how many stand side by side. A border of one
/// texel keeps neighbours apart. Both numbers are also in murk.frag.
const TILE: usize = 40;
const ROW: usize = 20;
/// Width of the block of smoke that repeats itself.
const PUFF: usize = 32;
/// What smoke takes from the light goes out in all directions, 4 pi of them.
const SCATTER: f32 = lamps::FAR / (4. * std::f32::consts::PI);

/// What never changes about the haze of a lamp.
struct Veil {
    /// The middle of its glass.
    at: V,
    /// Light is followed so far. Beyond it there is too little left to see.
    reach: f32,
    /// How much of the light one metre of this air scatters.
    thick: f32,
    /// The lamp is no point. This is about its radius, or that of the sign it stands for.
    core: f32,
    /// Shape of the lamp for the shader: 0 shines everywhere, 1 has a shade, 2 and 3 are
    /// tubes along x and z.
    form: f32,
}

/// Share of light that a metre of air sends astray. In a clean room it is next to nothing,
/// in a place where a machine drips and somebody smokes a few percent.
fn thickness(p: V) -> f32 {
    let Some(zone) = level().zones.iter().find(|z| z.holds(p)) else { return 0.010 };
    // Nobody lingers in the stairwell of the tower, and it is so narrow that every lamp is close.
    if p.0 < -12. && p.2 < -61. && p.1 > 0. && zone.open < 0.5 {
        return 0.0022;
    }
    match zone.name {
        "MERIDIAN STATION" => 0.0070,
        "MAINTENANCE" | "GENERATOR HALL" => 0.0095,
        "SERVICE LOBBY" | "PUMP HALL" | "LOADING DOCK" => 0.010,
        "LETHE HOUSE" | "WORKS CANTEEN" | "WORKERS' ROOMS" => 0.008,
        "EXECUTIVE GARDENS" => 0.006,
        "ARCHIVE" => 0.007,
        "LOBBY" => 0.0038,
        "OFFICES" | "NEURAL LABS" => 0.0022,
        "PENTHOUSE" => 0.004,
        // Fine rain.
        "ROOF TERRACE" => 0.0030,
        _ if zone.open > 0.5 => 0.0070,
        _ => 0.0024,
    }
}
impl Veil {
    fn new(l: &level::Lamp) -> Self {
        let sign = l.flicker >= 0. && fixtures::unseen(l);
        Self {
            at: l.p,
            reach: l.reach.min(7.),
            thick: thickness(l.p) * if sign || l.form == Form::Glow { 0.35 } else { 1. },
            core: match l.form {
                _ if l.flicker == level::FLAME => 0.3,
                _ if sign => 0.5,
                // The rings above the Memory Tree.
                Form::Bulb if l.reach > 15. => 0.8,
                Form::Glow => 0.35,
                Form::Shade => 0.10,
                _ => 0.07,
            },
            form: match (l.form, lamps::tube(l)) {
                (Form::Bulb | Form::Glow, _) => 0.,
                (_, None) => 1.,
                (_, Some(along)) => if along.0 > 0. { 2. } else { 3. },
            },
        }
    }
}

/// The direction that a place on a lamp's map stands for, both from -1 to 1. An octahedron
/// is unfolded into a square. Lamps that only shine down need no more than its lower half,
/// which fills the square after a turn by 45 degrees. murk.frag does it the other way round.
fn direction(x: f32, z: f32, half: bool) -> V {
    let (x, z) = if half { ((x + z) * 0.5, (x - z) * 0.5) } else { (x, z) };
    let y = x.abs() + z.abs() - 1.;
    if y > 0. {
        let fold = |a: f32, b: f32| (1. - b.abs()) * if a < 0. { -1. } else { 1. };
        V(fold(x, z), y, fold(z, x)).unit()
    } else {
        V(x, y, z).unit()
    }
}
/// How far one can see from a lamp in every direction, as parts of its reach.
fn map(tracer: Option<&bake::Tracer>, veil: &Veil) -> Vec<u8> {
    let wide = TILE + 2;
    let place = |i: usize| (((i as f32 - 0.5) / TILE as f32) * 2. - 1.).clamp(-1., 1.);
    (0..wide * wide)
        .map(|i| {
            let d = direction(place(i % wide), place(i / wide), veil.form > 0.5);
            let free = tracer.map_or(1., |t| t.view(veil.at, d, veil.reach) / veil.reach);
            (free.clamp(0., 1.) * 255.).round() as u8
        })
        .collect()
}
/// A block of uneven smoke that can be put next to itself without a seam: three sizes of
/// blots on top of each other, spread so that the whole range from 0 to 255 is used.
fn smoke() -> Vec<u8> {
    let noise = |cells: usize, x: f32, y: f32, z: f32| {
        let at = |x: usize, y: usize, z: usize| {
            let k = (x % cells) + (y % cells) * 61 + (z % cells) * 3571 + cells * 7919;
            let k = (k as u32).wrapping_mul(0x9e37_79b1);
            let k = (k ^ (k >> 15)).wrapping_mul(0x85eb_ca77);
            ((k ^ (k >> 13)) & 0xffff) as f32 / 65535.
        };
        let ease = |f: f32| f * f * (3. - 2. * f);
        let (i, j, k) = (x.floor(), y.floor(), z.floor());
        let (u, v, w) = (ease(x - i), ease(y - j), ease(z - k));
        let (i, j, k) = (i as usize, j as usize, k as usize);
        let mut sum = 0.;
        for (a, b, c) in (0..8).map(|n| (n & 1, n >> 1 & 1, n >> 2)) {
            let part = |on: usize, f: f32| if on == 1 { f } else { 1. - f };
            sum += at(i + a, j + b, k + c) * part(a, u) * part(b, v) * part(c, w);
        }
        sum
    };
    let n = PUFF;
    let raw: Vec<f32> = (0..n * n * n)
        .map(|i| {
            let p = [i % n, i / n % n, i / n / n].map(|v| v as f32 / n as f32);
            [(3usize, 0.55), (7, 0.3), (13, 0.15)]
                .iter()
                .map(|(cells, part)| noise(*cells, p[0] * *cells as f32, p[1] * *cells as f32, p[2] * *cells as f32) * part)
                .sum()
        })
        .collect();
    let (low, high) = raw.iter().fold((1f32, 0f32), |(a, b), v| (a.min(*v), b.max(*v)));
    raw.iter().map(|v| ((v - low) / (high - low) * 255.) as u8).collect()
}

/// The part of the picture where a ball can be seen: left, right, bottom, top, from -1 to 1.
/// Nothing if it is behind the camera or next to the picture.
fn frame(camera: &hall::Camera, p: V, radius: f32) -> Option<[f32; 4]> {
    if !camera.sees(p, radius) {
        return None;
    }
    let to = p - camera.eye;
    let depth = to.dot(camera.forward);
    let side = |axis: V, slope: f32| {
        let across = to.dot(axis);
        let far = depth.hypot(across);
        if far <= radius * 1.02 {
            return [-1., 1.];
        }
        // The two lines from the eye that touch the ball, as angles.
        let (mid, half) = (across.atan2(depth), (radius / far).asin());
        let edge = |a: f32| if a >= 1.55 { 1. } else if a <= -1.55 { -1. } else { (a.tan() / slope).clamp(-1., 1.) };
        [edge(mid - half), edge(mid + half)]
    };
    let ([a, b], [c, d]) = (side(camera.right, camera.wide), side(camera.up(), camera.tall));
    (a < b && c < d).then_some([a, b, c, d])
}

/// What is left of a part of the picture if only a box is of interest. Nothing if they do
/// not overlap. A box that reaches behind the camera changes nothing.
fn within(camera: &hall::Camera, low: V, high: V, part: [f32; 4]) -> Option<[f32; 4]> {
    let mut seen = [1f32, -1., 1., -1.];
    for k in 0..8 {
        let pick = |bit: usize, a: f32, b: f32| if k >> bit & 1 == 0 { a } else { b };
        let to = V(pick(0, low.0, high.0), pick(1, low.1, high.1), pick(2, low.2, high.2)) - camera.eye;
        let depth = to.dot(camera.forward);
        if depth < 0.1 {
            return Some(part);
        }
        let (x, y) = (to.dot(camera.right) / depth / camera.wide, to.dot(camera.up()) / depth / camera.tall);
        seen = [seen[0].min(x), seen[1].max(x), seen[2].min(y), seen[3].max(y)];
    }
    let [a, b, c, d] = part;
    let both = [a.max(seen[0]), b.min(seen[1]), c.max(seen[2]), d.min(seen[3])];
    (both[0] < both[1] && both[2] < both[3]).then_some(both)
}

pub(super) struct Murk {
    paint: u32,
    calm: u32,
    fb: u32,
    size: (i32, i32),
    veils: Vec<Veil>,
    /// Counts pictures.
    turn: u32,
}
impl Murk {
    pub unsafe fn load() -> Self {
        let veils: Vec<Veil> = lamps::drawn().iter().zip(&level().lamps).map(|(l, plan)| Veil { at: fixtures::glass(level(), plan), ..Veil::new(l) }).collect();
        let tracer = bake::air().map(|a| &a.tracer);
        let maps = bake::parallel(veils.len(), |i| map(tracer, &veils[i]));
        let wide = TILE + 2;
        let (w, h) = (ROW * wide, veils.len().div_ceil(ROW) * wide);
        let mut sheet = vec![0u8; w * h];
        for (i, tile) in maps.iter().enumerate() {
            for (y, line) in tile.chunks(wide).enumerate() {
                let at = (i / ROW * wide + y) * w + i % ROW * wide;
                sheet[at..at + wide].copy_from_slice(line);
            }
        }
        glPixelStorei(0x0cf5, 1);
        glActiveTexture(33984 + MAPS_UNIT);
        glBindTexture(3553, MAPS);
        for (key, value) in [(10240, 9729), (10241, 9729), (10242, 33071), (10243, 33071)] {
            glTexParameteri(3553, key, value);
        }
        glTexImage2D(3553, 0, 0x8229, w as i32, h as i32, 0, 6403, 5121, sheet.as_ptr());
        glActiveTexture(33984 + SMOKE_UNIT);
        glBindTexture(VOLUME, SMOKE);
        for key in [10240, 10241] {
            glTexParameteri(VOLUME, key, 9729);
        }
        for key in [10242, 10243, 0x8072] {
            glTexParameteri(VOLUME, key, 10497);
        }
        let n = PUFF as i32;
        glTexImage3D(VOLUME, 0, 0x8229, n, n, n, 0, 6403, 5121, smoke().as_ptr());
        glPixelStorei(0x0cf5, 4);
        glActiveTexture(33984);
        assert_eq!(glGetError(), 0, "haze failed to upload");
        let paint = compile(include_str!("murk.vert"), include_str!("murk.frag"));
        glUseProgram(paint);
        surface::sampler(paint, "nooks", post::NOOKS_UNIT as i32);
        surface::sampler(paint, "maps", MAPS_UNIT as i32);
        surface::sampler(paint, "smoke", SMOKE_UNIT as i32);
        let size = V((ROW * wide) as f32, h as f32, 0.);
        glUniform3f(glGetUniformLocation(paint, c"sheet".as_ptr().cast()), size.0, size.1, size.2);
        let calm = compile(
            "#version 120\nvoid main(){gl_Position=vec4(gl_Vertex.xy,0.,1.);}",
            include_str!("murk_calm.frag"),
        );
        glUseProgram(calm);
        surface::sampler(calm, "nooks", post::NOOKS_UNIT as i32);
        let mut fb = 0;
        glGenFramebuffers(1, &mut fb);
        Self { paint, calm, fb, size: (0, 0), veils, turn: 0 }
    }
    unsafe fn resize(&mut self, size: (i32, i32)) {
        if self.size == size {
            return;
        }
        self.size = size;
        for texture in [HAZE, HAZE + 1] {
            glBindTexture(3553, texture);
            for (key, value) in [(10240, 9729), (10241, 9729), (10242, 33071), (10243, 33071)] {
                glTexParameteri(3553, key, value);
            }
            // Eleven bits for a colour are plenty for something this soft, and adding up many
            // lamps takes half as long as with sixteen.
            glTexImage2D(3553, 0, 0x8c3a, size.0, size.1, 0, 6407, 5126, std::ptr::null());
            glFramebufferTexture2D(FBO, COLOR, 3553, texture, 0);
            assert_eq!(glCheckFramebufferStatus(FBO), 0x8cd5, "haze target {texture}");
        }
    }
    /// The lamps whose haze can be seen, the strongest first: which one, its light, and its
    /// part of the picture.
    fn choose(&self, g: &Game, camera: &hall::Camera) -> Vec<(usize, V, [f32; 4])> {
        let mut found: Vec<(f32, usize, V, [f32; 4])> = level()
            .lamps
            .iter()
            .zip(&self.veils)
            .enumerate()
            .filter_map(|(i, (l, veil))| {
                let light = lamps::shine(g, i) * (veil.thick * SCATTER);
                let bright = light.0.max(light.1).max(light.2);
                let far = (veil.at - camera.eye).len();
                if bright < 1e-4 || far > 70. {
                    return None;
                }
                let part = frame(camera, veil.at, veil.reach)?;
                // It ends at the walls of the room as well.
                let ball = V(veil.reach, veil.reach, veil.reach);
                let (a, b) = (veil.at - ball, veil.at + ball);
                let low = V(a.0.max(l.min.0), a.1.max(l.min.1), a.2.max(l.min.2));
                let high = V(b.0.min(l.max.0), b.1.min(l.max.1), b.2.min(l.max.2));
                let part = within(camera, low, high, part)?;
                Some((bright / (far + 1.), i, light, part))
            })
            .collect();
        found.sort_by(|a, b| b.0.total_cmp(&a.0));
        found.truncate(MOST);
        found.into_iter().map(|(_, i, light, part)| (i, light, part)).collect()
    }
    /// Draw the haze of all lamps in view, at half the `size` of the picture. The distances
    /// of what is in it are already there (nooks.frag).
    pub unsafe fn draw(&mut self, g: &Game, camera: &hall::Camera, size: (i32, i32)) {
        glBindFramebuffer(FBO, self.fb);
        self.resize(((size.0 / 2).max(1), (size.1 / 2).max(1)));
        let (w, h) = self.size;
        glViewport(0, 0, w, h);
        glFramebufferTexture2D(FBO, COLOR, 3553, HAZE, 0);
        glClearColor(0., 0., 0., 0.);
        glClear(16384);
        let all = self.choose(g, camera);
        if !all.is_empty() {
            glUseProgram(self.paint);
            let at = |name: &[u8]| glGetUniformLocation(self.paint, name.as_ptr());
            let set = |name: &[u8], v: V| glUniform3f(at(name), v.0, v.1, v.2);
            set(b"target\0", V(w as f32, h as f32, 0.));
            set(b"eyeAt\0", camera.eye);
            set(b"eyeAhead\0", camera.forward);
            set(b"eyeRight\0", camera.right * camera.wide);
            set(b"eyeUp\0", camera.up() * camera.tall);
            // Smoke creeps and rises, a hand's width in a second.
            let t = g.clock * 0.05;
            set(b"drift\0", V(t, -t * 0.7, t * 0.4));
            // Seven has no divisor in common with the sixteen places of the pattern.
            glUniform1f(at(b"turn\0"), (self.turn * 7 % 16) as f32);
            self.turn = self.turn.wrapping_add(1);
            let mut rows = [[[0f32; 4]; MOST]; 4];
            for (n, (i, light, _)) in all.iter().enumerate() {
                let (l, veil) = (&level().lamps[*i], &self.veils[*i]);
                rows[0][n] = [veil.at.0, veil.at.1, veil.at.2, veil.reach];
                rows[1][n] = [light.0, light.1, light.2, veil.form];
                rows[2][n] = [l.min.0, l.min.1, l.min.2, veil.core];
                rows[3][n] = [l.max.0, l.max.1, l.max.2, *i as f32];
            }
            for (name, row) in [&b"lampAt\0"[..], b"lampIs\0", b"lampLow\0", b"lampHigh\0"].iter().zip(&rows) {
                glUniform4fv(at(name), all.len() as i32, row.as_ptr());
            }
            glEnable(3042);
            glBlendFunc(1, 1);
            glBegin(7);
            for (n, (_, _, [a, b, c, d])) in all.iter().enumerate() {
                quad(V(*a, *c, n as f32), X * (b - a), Y * (d - c));
            }
            glEnd();
            glBlendFunc(770, 771);
            glDisable(3042);
            glUseProgram(self.calm);
            for (from, to, turn) in [(HAZE, HAZE + 1, 0.), (HAZE + 1, HAZE, 1.)] {
                glFramebufferTexture2D(FBO, COLOR, 3553, to, 0);
                glBindTexture(3553, from);
                glUniform3f(glGetUniformLocation(self.calm, c"target".as_ptr().cast()), w as f32, h as f32, turn);
                glBegin(7);
                quad(V(-1., -1., 0.), X * 2., Y * 2.);
                glEnd();
            }
            glUseProgram(0);
        }
        glActiveTexture(33984 + UNIT);
        glBindTexture(3553, HAZE);
        glActiveTexture(33984);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Straight down is the middle of the map, and every direction has unit length.
    #[test]
    fn a_map_covers_all_that_a_lamp_can_see() {
        for half in [true, false] {
            assert!((direction(0., 0., half) + Y).len() < 1e-4);
            let mut low = 1f32;
            for i in 0..=20 {
                for k in 0..=20 {
                    let d = direction(i as f32 / 10. - 1., k as f32 / 10. - 1., half);
                    assert!((d.len() - 1.).abs() < 1e-3, "{d:?}");
                    low = low.min(-d.1);
                }
            }
            // A lamp with a shade looks down and to the sides, a bare bulb also up.
            assert!(if half { low > -1e-3 } else { low < -0.99 }, "{low}");
        }
    }
    #[test]
    fn smoke_repeats_without_a_seam() {
        let (all, n) = (smoke(), PUFF);
        let at = |x: usize, y: usize, z: usize| all[z * n * n + y * n + x] as i32;
        let (mut inside, mut seam) = (0, 0);
        for y in 0..n {
            for z in 0..n {
                inside += (at(15, y, z) - at(16, y, z)).abs();
                seam += (at(n - 1, y, z) - at(0, y, z)).abs();
            }
        }
        assert!(seam < inside * 2, "{seam} against {inside}");
    }
    /// The rectangle of a lamp holds every point of its ball that the camera sees.
    #[test]
    fn haze_is_never_cut_off_by_its_frame() {
        let camera = hall::Camera::new(V(0., 1.6, 0.), 30., -10., 1.6, 0.6);
        for i in 0..400 {
            let r = |k: usize| ((i * 37 + k * 101) as f32 * 0.7548777).fract() * 2. - 1.;
            let ball = V(r(1) * 14., r(2) * 6. + 1., r(3) * 14.);
            let part = frame(&camera, ball, 3.);
            for k in 0..60 {
                let p = ball + direction(r(k + 5), r(k * 3 + 6), false) * 2.99;
                let to = p - camera.eye;
                let depth = to.dot(camera.forward);
                if depth < 0.05 {
                    continue;
                }
                let x = to.dot(camera.right) / depth / camera.wide;
                let y = to.dot(camera.up()) / depth / camera.tall;
                if x.abs() < 1. && y.abs() < 1. {
                    let part = part.expect("the ball is in the picture");
                    let holds = |[a, b, c, d]: [f32; 4]| x > a - 1e-3 && x < b + 1e-3 && y > c - 1e-3 && y < d + 1e-3;
                    assert!(holds(part), "{x} {y} {part:?}");
                    // The same for the room around it, as long as the point is inside.
                    let (low, high) = (ball - V(1.5, 1., 2.), ball + V(1., 2., 1.2));
                    let inside = p.0 > low.0 && p.0 < high.0 && p.1 > low.1 && p.1 < high.1 && p.2 > low.2 && p.2 < high.2;
                    assert!(!inside || within(&camera, low, high, part).is_some_and(holds), "{x} {y} {part:?}");
                }
            }
        }
    }
}
