//! Draws what clutter.rs has put into the level: about fifty kinds of furniture,
//! tools and rubbish, from photographed models (tools/pack_clutter.py).
//!
//! All pictures live in four texture arrays, so the whole tower can be furnished
//! without changing textures. Each thing is lit where it stands. As it never
//! moves, the slow part of that is measured once, at the start (lamps::Spot).
use super::*;
use crate::clutter::{Fit, Piece, Rest, Thing};

extern "C" {
    fn glCompressedTexImage3D(
        k: u32, level: i32, format: u32, w: i32, h: i32, d: i32, border: i32, size: i32, data: *const u8,
    );
    fn glActiveTexture(unit: u32);
    fn glUniform4f(loc: i32, x: f32, y: f32, z: f32, w: f32);
}
const ARRAY: u32 = 0x8c1a;
/// Texture units 22 to 25, and as many texture names from 970 on.
const UNIT: u32 = 22;
const NAMES: u32 = 970;

/// A thing with everything known about it that does not change.
struct Placed {
    thing: Thing,
    shape: usize,
    /// Middle and radius, to leave out what is not in the picture.
    mid: V,
    radius: f32,
    /// How far away it can still be made out.
    far: f32,
    /// Whether the houses at the start hide it, and from where that was last asked.
    /// None for everything that stands somewhere else.
    behind: Option<std::cell::Cell<(V, bool)>>,
    spot: Option<lamps::Spot>,
}
pub(super) struct Litter {
    pub program: u32,
    slots: lamps::Slots,
    eye: i32,
    place: i32,
    stretch: i32,
    tilt: i32,
    bulk: i32,
    rim: i32,
    shapes: Vec<Mesh>,
    /// A square on the ground, one metre wide.
    shade: Mesh,
    /// The same on a wall: lamplight around a painting.
    halo: Mesh,
    things: Vec<Placed>,
}

/// One texture array from the packed pictures.
unsafe fn upload(unit: u32, pictures: &assets::Pictures, data: &[u8]) {
    glActiveTexture(33984 + unit);
    glBindTexture(ARRAY, NAMES + unit - UNIT);
    let layer = data.len() / pictures.count;
    let mut from = 0;
    for level in 0..pictures.levels {
        let side = pictures.size >> level;
        let bytes = side.div_ceil(4).pow(2) * 16;
        // The file goes layer by layer, the graphics card wants level by level.
        let mut out = Vec::with_capacity(bytes * pictures.count);
        for i in 0..pictures.count {
            out.extend_from_slice(&data[i * layer + from..][..bytes]);
        }
        let (side, count) = (side as i32, pictures.count as i32);
        glCompressedTexImage3D(ARRAY, level as i32, 0x83f3, side, side, count, 0, out.len() as i32, out.as_ptr());
        from += bytes;
    }
    glTexParameteri(ARRAY, 10241, 9987); // trilinear
    glTexParameteri(ARRAY, 10240, 9729);
    glTexParameteri(ARRAY, 0x84fe, 8); // stay sharp at a slant
    glActiveTexture(33984);
    assert_eq!(glGetError(), 0, "clutter pictures failed to upload");
}

/// Where to look for lamps around a thing: above it, and just outside its sides.
fn around(t: &Thing) -> [V; 6] {
    let b = t.bounds();
    let h = b.h + V(0.06, 0., 0.06);
    [
        b.p + Y * (b.h.1 + 0.05),
        b.p + V(h.0, b.h.1 * 0.3, 0.),
        b.p + V(-h.0, b.h.1 * 0.3, 0.),
        b.p + V(0., b.h.1 * 0.3, h.2),
        b.p + V(0., b.h.1 * 0.3, -h.2),
        b.p + Y * (b.h.1 + 0.4),
    ]
}

impl Litter {
    /// `imported` is false with --procedural: plain gray boxes, no files.
    /// Has to run after the light was baked.
    pub unsafe fn load(legacy: bool, imported: bool) -> Self {
        let program = compile(include_str!("litter.vert"), &lit(include_str!("litter.frag")));
        glUseProgram(program);
        for (i, name) in ["bigColour", "bigFinish", "smallColour", "smallFinish"].into_iter().enumerate() {
            surface::sampler(program, name, UNIT as i32 + i as i32);
        }
        let bytes = if imported { assets::read("clutter.ncl") } else { Vec::new() };
        let shapes = if imported {
            let all = assets::clutter(&bytes).unwrap_or_else(|e| panic!("clutter.ncl: {e}"));
            for (i, p) in [&all.large, &all.small].into_iter().enumerate() {
                upload(UNIT + i as u32 * 2, p, p.colour);
                upload(UNIT + i as u32 * 2 + 1, p, p.finish);
            }
            Piece::ALL
                .iter()
                .map(|piece| {
                    let item = all.items.iter().find(|i| i.name == piece.name());
                    Mesh::furniture(legacy, item.unwrap_or_else(|| panic!("{} is not in clutter.ncl", piece.name())))
                })
                .collect()
        } else {
            plain();
            Piece::ALL.iter().map(|piece| Mesh::build(legacy, |b| stand_in(b, *piece))).collect()
        };
        // Goods get the light of their shelf: between its boards they would
        // measure nothing but shade.
        let mut holder = level().things[0];
        let things = level()
            .things
            .iter()
            .map(|t| {
                if t.fit != Fit::Stowed {
                    holder = *t;
                }
                let lit = holder.bounds();
                let b = t.bounds();
                let radius = b.h.len();
                let indoors = level::eastside::room_at(b.p).is_some();
                Placed {
                    thing: *t,
                    shape: Piece::ALL.iter().position(|p| *p == t.item).unwrap(),
                    mid: b.p,
                    radius,
                    far: (radius * 75.).clamp(16., if indoors { 24. } else { 75. }),
                    behind: level::eastside::inside(b.p).then(|| std::cell::Cell::new((V(1e9, 0., 0.), false))),
                    spot: lamps::Spot::measure(lit.p, lit.h, &around(&holder)),
                }
            })
            .collect();
        let find = |name: &[u8]| glGetUniformLocation(program, name.as_ptr());
        let litter = Self {
            program,
            slots: lamps::Slots::find(program),
            eye: find(b"eye\0"),
            place: find(b"place\0"),
            stretch: find(b"stretch\0"),
            tilt: find(b"tilt\0"),
            bulk: find(b"bulk\0"),
            rim: find(b"rim\0"),
            shapes,
            shade: Mesh::build(legacy, |b| {
                b.normal(0., 1., 0.);
                b.tag([0., 0., -1., 1.]);
                b.quad(V(-0.5, 0., -0.5), Z, X);
            }),
            halo: Mesh::build(legacy, |b| {
                b.normal(0., 0., 1.);
                for (u, v) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
                    b.tag([u, v, -2., 1.]);
                    b.vertex(V(u - 0.5, v - 0.5, 0.));
                }
            }),
            things,
        };
        glUseProgram(0);
        litter
    }

    /// One thing that is not part of the level's lists, such as a camera on its
    /// bracket. `tilt` leans it forwards, in radians. `glow` is light of its own
    /// that falls on it.
    pub unsafe fn show(&self, g: &Game, camera: &hall::Camera, item: Piece, p: V, turn: f32, tilt: f32, glow: V) {
        if !camera.sees(p, 0.8) || (p - camera.eye).len() > 60. {
            return;
        }
        let mut light = lamps::at(g, p);
        light.glow = light.glow + glow;
        self.slots.set(g, &light);
        let size = item.size();
        glUniform3f(self.eye, camera.eye.0, camera.eye.1, camera.eye.2);
        glUniform4f(self.place, p.0, p.1, p.2, turn);
        glUniform4f(self.bulk, size.0, size.1, size.2, 1.);
        glUniform3f(self.stretch, 1., 1., 1.);
        glUniform3f(self.tilt, tilt, 0., 0.);
        self.shapes[Piece::ALL.iter().position(|q| *q == item).unwrap()].draw();
        glUniform3f(self.tilt, 0., 0., 0.);
        glUseProgram(0);
        glTexCoord3f(0., 0., 0.);
    }

    /// Light on the edges of whatever `show` draws next, until it is set back to O.
    pub unsafe fn rim(&self, light: V) {
        glUseProgram(self.program);
        glUniform3f(self.rim, light.0, light.1, light.2);
        glUseProgram(0);
    }

    pub unsafe fn draw(&self, g: &Game, camera: &hall::Camera) {
        glUseProgram(self.program);
        glUniform3f(self.eye, camera.eye.0, camera.eye.1, camera.eye.2);
        glUniform3f(self.stretch, 1., 1., 1.);
        let below = camera.eye.1 < -1.;
        let mut seen: Vec<(f32, &Placed)> = self
            .things
            .iter()
            // The ground hides one world from the other, except near stairs.
            .filter(|t| (t.mid.1 < 0.) == below || (t.mid - camera.eye).len() < 22.)
            .map(|t| ((t.mid - camera.eye).len(), t))
            .filter(|(d, t)| *d < t.far && camera.sees(t.mid, t.radius))
            .filter(|(d, t)| {
                let Some(known) = &t.behind else { return true };
                if *d < 6. {
                    return true;
                }
                // Asked again after a short step. Not all of them after the same one.
                let (from, hidden) = known.get();
                if (camera.eye - from).len() < 0.2 + 0.15 * (t.mid.0 * 7. + t.mid.2 * 3.).fract().abs() {
                    return !hidden;
                }
                let hidden = level::eastside::hides(camera.eye, t.mid, t.radius);
                known.set((camera.eye, hidden));
                !hidden
            })
            .collect();
        // Nearest first, so that hidden pixels are rejected before shading.
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, t) in &seen {
            let mut light = t.spot.as_ref().map_or_else(|| lamps::at(g, t.mid), |s| s.now(g));
            if lamp_on(g, t) {
                light.glow = light.glow + PICTURE_LAMP * 0.62;
            }
            self.slots.set(g, &light);
            let (p, size) = (t.thing.p, t.thing.item.size());
            let hung = matches!(t.thing.item.rest(), Rest::Hung(_) | Rest::Flat) as u8 as f32;
            // Paint lets the wall show through: blended, and not in the depth.
            let paint = t.thing.item.paint();
            if paint {
                glEnable(3042);
                glBlendFunc(770, 771);
                glDepthMask(0);
            }
            glUniform4f(self.place, p.0, p.1, p.2, t.thing.turn);
            glUniform4f(self.bulk, size.0, size.1, size.2, hung + paint as u8 as f32);
            self.shapes[t.shape].draw();
            if paint {
                glDepthMask(1);
                glDisable(3042);
            }
        }
        // A soft shadow where each of them touches the ground.
        glEnable(3042);
        glBlendFunc(770, 771);
        glDepthMask(0);
        for (_, t) in seen.iter().filter(|(d, _)| *d < 30.) {
            if matches!(t.thing.item.rest(), Rest::Hung(_) | Rest::Flat) {
                continue;
            }
            let (p, size) = (t.thing.p, t.thing.item.size());
            glUniform4f(self.place, p.0, p.1 + 0.007, p.2, t.thing.turn);
            glUniform4f(self.bulk, size.0, size.1, size.2, 0.);
            glUniform3f(self.stretch, size.0 + 0.3, 1., size.2 + 0.3);
            self.shade.draw();
        }
        // And the light of the little lamps on the wall around the paintings.
        glBlendFunc(1, 1);
        for (_, t) in seen.iter().filter(|(d, t)| *d < 40. && lamp_on(g, t)) {
            let (size, turn) = (t.thing.item.size(), t.thing.turn);
            let p = t.thing.p + V(turn.sin(), 0., turn.cos()) * 0.004 + Y * 0.1;
            glUniform4f(self.place, p.0, p.1, p.2, turn);
            glUniform4f(self.bulk, PICTURE_LAMP.0, PICTURE_LAMP.1, PICTURE_LAMP.2, 0.);
            glUniform3f(self.stretch, size.0 + 1.1, size.1 + 1.2, 1.);
            self.halo.draw();
        }
        glDepthMask(1);
        glDisable(3042);
        glUseProgram(0);
        glTexCoord3f(0., 0., 0.);
    }
}

/// Colour of the lamps above the paintings (fittings.rs builds the lamps).
const PICTURE_LAMP: V = V(1., 0.74, 0.44);
fn lamp_on(g: &Game, t: &Placed) -> bool {
    t.thing.item.framed() && g.power[hall::circuit(t.mid + Y * 0.1, 1.) as usize]
}

/// One gray pixel for every picture, for --procedural.
unsafe fn plain() {
    // Opacity 255 and gray; then a flat surface, dull and not metal.
    let colour = [255u8, 255, 0, 0, 0, 0, 0, 0, 0xae, 0x73, 0xae, 0x73, 0, 0, 0, 0];
    let finish = [128u8, 128, 0, 0, 0, 0, 0, 0, 0x00, 0xb4, 0x00, 0xb4, 0, 0, 0, 0];
    for (i, block) in [colour, finish, colour, finish].iter().enumerate() {
        glActiveTexture(33984 + UNIT + i as u32);
        glBindTexture(ARRAY, NAMES + i as u32);
        glCompressedTexImage3D(ARRAY, 0, 0x83f3, 4, 4, 1, 0, 16, block.as_ptr());
        glTexParameteri(ARRAY, 10241, 9728);
        glTexParameteri(ARRAY, 10240, 9728);
    }
    glActiveTexture(33984);
}
/// A box of the right size.
fn stand_in(b: &mut Batch, piece: Piece) {
    b.tag([0.5, 0.5, 100., 1.]);
    let size = piece.size();
    let middle = match piece.rest() {
        Rest::Hung(_) => Z * (size.2 * 0.5),
        _ => Y * (size.1 * 0.5),
    };
    box_faces(b, middle, size * 0.98);
}
