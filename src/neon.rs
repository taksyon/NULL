//! Neon signs: bent glass tubes, their glow on the wall behind, and lit letters.
//!
//! tools/draw_signs.py draws all of them into one picture (assets/packed/signs.nsg).
//! Here they are looked up by name and hung in the world, two thin quads each: one on
//! the wall for the glow, one a little in front of it for the tubes. Quads only add
//! light, so whatever is behind them stays visible. Without the picture the signs fall
//! back to letters made of dots.
use super::*;
extern "C" {
    fn glColorMask(r: u8, g: u8, b: u8, a: u8);
}
use std::sync::OnceLock;

extern "C" {
    fn glActiveTexture(unit: u32);
    fn glGenerateMipmap(kind: u32);
    fn glUniform1fv(loc: i32, n: i32, v: *const f32);
    fn glTexImage2D(
        k: u32, l: i32, f: i32, w: i32, h: i32, b: i32, format: u32, ty: u32, data: *const u8,
    );
}
/// Texture unit and texture name of the picture.
const UNIT: u32 = slots::SIGNS.unit;
const PICTURE: u32 = slots::SIGNS.name;

/// Where a sign is in the picture. Lengths are in rows of 100 drawing units.
#[derive(Clone, Copy, Debug)]
pub(super) struct Shape {
    pub area: [f32; 4],
    pub wide: f32,
    pub tall: f32,
    /// Room for the glow on every side.
    pub margin: f32,
    /// Flat letters that are lit from behind, instead of tubes.
    flat: bool,
}
struct Atlas {
    size: (i32, i32),
    shapes: HashMap<String, Shape>,
    pixels: Vec<u8>,
}

fn atlas() -> Option<&'static Atlas> {
    static ATLAS: OnceLock<Option<Atlas>> = OnceLock::new();
    ATLAS.get_or_init(|| parse(&crate::assets::find("signs.nsg")?)).as_ref()
}
/// Take the next bytes of a file.
fn take<'a>(rest: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
    let (a, b) = rest.split_at_checked(n)?;
    *rest = b;
    Some(a)
}
fn word(rest: &mut &[u8]) -> Option<u32> {
    Some(u32::from_le_bytes(take(rest, 4)?.try_into().ok()?))
}
fn parse(data: &[u8]) -> Option<Atlas> {
    let mut rest = data.strip_prefix(b"NSG1")?;
    let (w, h, count) = (word(&mut rest)?, word(&mut rest)?, word(&mut rest)?);
    let mut shapes = HashMap::new();
    for _ in 0..count {
        let long = word(&mut rest)? as usize;
        let name = String::from_utf8(take(&mut rest, long)?.to_vec()).ok()?;
        let flat = word(&mut rest)? == 1;
        let mut n = [0f32; 7];
        for x in &mut n {
            *x = f32::from_bits(word(&mut rest)?);
        }
        shapes.insert(name, Shape { area: [n[0], n[1], n[2], n[3]], wide: n[4], tall: n[5], margin: n[6], flat });
    }
    (rest.len() == (w * h * 4) as usize).then(|| Atlas { size: (w as i32, h as i32), shapes, pixels: rest.to_vec() })
}
/// Is there a drawing of this sign?
pub(super) fn find(name: &str) -> Option<Shape> {
    atlas()?.shapes.get(name).copied()
}

/// One sign in its place.
#[derive(Clone, Debug)]
pub(super) struct Hung {
    pub name: String,
    /// Middle of the sign, and the direction in which it is read.
    pub mid: V,
    pub right: V,
    /// Metres per row of 100 drawing units.
    pub row: f32,
    /// How far the tubes stand in front of the wall behind them.
    pub gap: f32,
    pub colors: (u32, u32),
    /// 1 is bright neon.
    pub power: f32,
    /// Has a loose contact, in its own rhythm. 0 for signs that work.
    pub fault: f32,
    /// Goes dark together with this circuit.
    pub circuit: Circuit,
}

/// How brightly a sign shines on average, with its width and height including the glow around
/// it. The numbers are those of neon.frag for a sign far away. None without the picture.
pub(super) fn average(s: &Hung) -> Option<(V, f32, f32)> {
    let (a, shape) = (atlas()?, find(&s.name)?);
    let (w, h) = (a.size.0 as f32, a.size.1 as f32);
    let [left, top, right, bottom] = shape.area;
    let (mut one, mut two, mut count) = (0., 0., 0.);
    for y in ((top * h) as usize..(bottom * h) as usize).step_by(3) {
        for x in ((left * w) as usize..(right * w) as usize).step_by(3) {
            let Some(p) = a.pixels.get((y * a.size.0 as usize + x) * 4..).and_then(|p| p.first_chunk::<4>()) else { continue };
            let (second, burns) = (p[2] as f32 / 255., p[3] as f32 / 255.);
            one += burns * (1. - second);
            two += burns * second;
            count += 1.;
        }
    }
    let bright = if shape.flat { 1.73 } else { 3.4 } * s.power / f32::max(count, 1.);
    let light = lamps::linear(s.colors.0) * (one * bright) + lamps::linear(s.colors.1) * (two * bright);
    let whole = |v: f32| (v + 2. * shape.margin) * s.row;
    Some((light, whole(shape.wide), whole(shape.tall)))
}

/// The second colour of signs that don't ask for a certain one.
pub(super) fn partner(color: u32) -> u32 {
    let (r, g, b) = (color >> 16, color >> 8 & 255, color & 255);
    if r > g && r > b {
        // With red and orange goes blue, with pink turquoise.
        if b > 70 { 0x49dbe6 } else { 0x58b8ff }
    } else if g >= r && b >= r && b * 10 > g * 8 {
        0xff4a80
    } else {
        0xffa648
    }
}

fn build(b: &mut Batch, signs: &[Hung]) {
    for s in signs {
        let shape = find(&s.name).unwrap_or_else(|| panic!("no drawing of the sign {:?}", s.name));
        let out = V(-s.right.2, 0., s.right.0);
        let half = |v: f32| (v * 0.5 + shape.margin) * s.row;
        let (x, y) = (s.right * half(shape.wide), Y * half(shape.tall));
        let [left, top, right, bottom] = shape.area;
        // The second colour travels in the normal, which nothing here needs.
        let c = |shift: u32| (s.colors.1 >> shift & 255) as f32 / 255.;
        b.normal(c(16), c(8), c(0));
        b.color(s.colors.0, s.fault);
        for layer in 0..2 {
            if layer == 0 && shape.flat {
                continue;
            }
            let mid = s.mid + out * if layer == 0 { 0.006 } else { s.gap };
            let code = (layer + 2 * shape.flat as i32 + 4 * s.circuit as i32) as f32;
            for (u, v, p) in [
                (left, bottom, mid - x - y),
                (right, bottom, mid + x - y),
                (right, top, mid + x + y),
                (left, top, mid - x + y),
            ] {
                b.tag([u, v, s.power, code]);
                b.vertex(p);
            }
        }
    }
}

pub(super) struct Neon {
    pub program: u32,
    mesh: Option<Mesh>,
}
impl Neon {
    pub unsafe fn load(legacy: bool, signs: &[Hung]) -> Self {
        let program = compile(include_str!("neon.vert"), &lit(include_str!("neon.frag")));
        let Some(a) = atlas().filter(|_| !signs.is_empty()) else { return Self { program, mesh: None } };
        glUseProgram(program);
        surface::sampler(program, "signs", UNIT as i32);
        glUseProgram(0);
        glActiveTexture(33984 + UNIT);
        glBindTexture(3553, PICTURE);
        glTexImage2D(3553, 0, 0x8058, a.size.0, a.size.1, 0, 6408, 5121, a.pixels.as_ptr());
        // Trilinear, no repetition, and sharp when seen from the side.
        for (key, value) in [(10241, 9987), (10240, 9729), (10242, 33071), (10243, 33071), (0x84fe, 8)] {
            glTexParameteri(3553, key, value);
        }
        glGenerateMipmap(3553);
        glActiveTexture(33984);
        assert_eq!(glGetError(), 0, "signs failed to upload");
        Self { program, mesh: Some(Mesh::build(legacy, |b| build(b, signs))) }
    }
    /// Add the light of all signs to what has been drawn so far. `deep`: also note how far
    /// away the tubes are.
    pub unsafe fn draw(&self, g: &Game, eye: V, deep: bool) {
        let Some(mesh) = &self.mesh else { return };
        glUseProgram(self.program);
        let find = |name: &[u8]| glGetUniformLocation(self.program, name.as_ptr());
        glUniform3f(find(b"eye\0"), eye.0, eye.1, eye.2);
        glUniform3f(find(b"weather\0"), g.clock, 0., 0.);
        let live: Vec<f32> = Circuit::ALL.iter().map(|&c| g.live(c) as u8 as f32).collect();
        glUniform1fv(find(b"live\0"), live.len() as i32, live.as_ptr());
        glEnable(3042);
        glBlendFunc(1, 771);
        glDepthMask(0);
        mesh.draw();
        glDepthMask(1);
        // Once more without colour: where a tube glows, its own distance counts and not
        // that of the wall behind it, or steady.frag would smear the letters.
        if deep {
            let cut = find(b"cut\0");
            glUniform3f(cut, 1., 0., 0.);
            glColorMask(0, 0, 0, 0);
            mesh.draw();
            glColorMask(1, 1, 1, 0);
            glUniform3f(cut, 0., 0., 0.);
        }
        glBlendFunc(770, 771);
        glDisable(3042);
        glUseProgram(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn every_sign_has_a_drawing_and_a_size() {
        let l = level();
        let b = fittings::scenery(l);
        assert!(b.signs.len() > 40, "only {} signs", b.signs.len());
        for s in &b.signs {
            let shape = find(&s.name).unwrap_or_else(|| panic!("no drawing of {:?}", s.name));
            // The name on the roof of Lethe House is 20 m long, everything else much smaller.
            assert!(shape.wide * s.row < 21. && shape.tall * s.row < 8., "{:?} is huge", s.name);
            assert!(shape.tall * s.row > 0.03, "{:?} is tiny", s.name);
        }
    }
    #[test]
    #[cfg_attr(not(packed), ignore = "needs assets/packed")]
    fn damaged_pictures_are_refused() {
        let bytes = crate::assets::read("signs.nsg");
        assert!(parse(&bytes).is_some());
        assert!(parse(&bytes[..bytes.len() - 1]).is_none());
        assert!(parse(b"NSG1").is_none());
        assert!(parse(b"nope").is_none());
    }
}
