//! Draws what clutter.rs has put into the level: about fifty kinds of furniture,
//! tools and rubbish, from photographed models (tools/pack_clutter.py).
//!
//! All pictures live in four texture arrays, so the whole tower can be furnished
//! without changing textures. Each thing is lit where it stands. As it never
//! moves, the slow part of that is measured once, at the start (lamps::Spot).
use super::*;
use crate::clutter::{Fit, Piece, Rest, Thing, PILE};

extern "C" {
    fn glCompressedTexImage3D(
        k: u32, level: i32, format: u32, w: i32, h: i32, d: i32, border: i32, size: i32, data: *const u8,
    );
    fn glActiveTexture(unit: u32);
    fn glUniform2f(loc: i32, x: f32, y: f32);
    fn glUniform4f(loc: i32, x: f32, y: f32, z: f32, w: f32);
}
const ARRAY: u32 = 0x8c1a;
/// Four texture units, and as many names.
const UNIT: u32 = slots::LITTER.unit;
const NAMES: u32 = slots::LITTER.name;

/// A thing with everything known about it that does not change.
struct Placed {
    thing: Thing,
    shape: usize,
    /// Middle and radius, to leave out what is not in the picture.
    mid: V,
    radius: f32,
    half: V,
    /// How far away it can still be made out.
    far: f32,
    /// Where the eye was when somebody last asked whether walls hide it, and the answer.
    behind: std::cell::Cell<(V, bool)>,
    spot: Option<lamps::Spot>,
    /// What its shadow falls on: the floor, or the rug that lies there.
    ground: f32,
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
    shade_at: i32,
    shade_light: i32,
    shapes: Vec<Mesh>,
    /// Which of them are only plain boxes, because the file with the model is missing.
    bare: Vec<bool>,
    /// Draws the soft shadows on the ground.
    under: u32,
    /// A square on a wall, one metre wide: lamplight around a painting.
    halo: Mesh,
    things: Vec<Placed>,
}

/// One texture array from the packed pictures of all files, one behind the other.
unsafe fn upload(unit: u32, files: &[assets::Pictures], data: for<'a> fn(&'a assets::Pictures<'a>) -> &'a [u8]) {
    glActiveTexture(33984 + unit);
    glBindTexture(ARRAY, NAMES + unit - UNIT);
    let (size, levels) = (files[0].size, files[0].levels);
    let count: usize = files.iter().map(|f| f.count).sum();
    let mut from = 0;
    for level in 0..levels {
        let side = size >> level;
        let bytes = side.div_ceil(4).pow(2) * 16;
        // The files go layer by layer, the graphics card wants level by level.
        let mut out = Vec::with_capacity(bytes * count);
        for f in files.iter().filter(|f| f.count > 0) {
            for layer in data(f).chunks_exact(data(f).len() / f.count) {
                out.extend_from_slice(&layer[from..][..bytes]);
            }
        }
        let (side, count) = (side as i32, count as i32);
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
    if t.item.rest() == Rest::Flat && b.h.0.min(b.h.2) > 0.5 {
        // A rug is as wide as the room. The dark below the table in its middle does not speak
        // for the rest of it.
        let at = |x: f32, z: f32| b.p + V(b.h.0 * x, b.h.1 + 0.05, b.h.2 * z);
        return [at(-0.9, -0.9), at(0.9, -0.9), at(-0.9, 0.9), at(0.9, 0.9), at(0.9, 0.35), at(-0.9, -0.35)];
    }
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
        surface::sampler(program, "soils", skins::SOILS as i32);
        let files = if imported { assets::furniture() } else { Vec::new() };
        let mut bare = vec![true; Piece::ALL.len()];
        let shapes = if imported {
            let read = |(name, bytes)| assets::clutter(bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
            let all: Vec<_> = std::thread::scope(|s| {
                let work: Vec<_> = files.iter().map(|(name, bytes)| s.spawn(move || read((name, bytes)))).collect();
                work.into_iter().map(|w| w.join().unwrap()).collect()
            });
            let large: Vec<_> = all.iter().map(|f| f.large).collect();
            let small: Vec<_> = all.iter().map(|f| f.small).collect();
            for (i, p) in [large, small].into_iter().enumerate() {
                upload(UNIT + i as u32 * 2, &p, |p| p.colour);
                upload(UNIT + i as u32 * 2 + 1, &p, |p| p.finish);
            }
            Piece::ALL
                .iter()
                .enumerate()
                .map(|(n, piece)| {
                    let mut before = [0, 0];
                    for f in &all {
                        if let Some(item) = f.items.iter().find(|i| i.name == piece.name()) {
                            bare[n] = false;
                            return Mesh::furniture(legacy, item, before);
                        }
                        before = [before[0] + f.large.count, before[1] + f.small.count];
                    }
                    // From a file that this copy of the game does not have.
                    Mesh::build(legacy, |b| stand_in(b, *piece))
                })
                .collect()
        } else {
            plain();
            Piece::ALL.iter().map(|piece| Mesh::build(legacy, |b| stand_in(b, *piece))).collect()
        };
        // Goods get the light of their shelf: between its boards they would
        // measure nothing but shade. Others only stand beside the last thing in the list.
        let mut holder = level().things[0];
        let rugs: Vec<(Thing, Block)> = level().things.iter().filter(|t| t.item.rest() == Rest::Flat).map(|t| (*t, t.bounds())).collect();
        let on_rug = |p: V| {
            let below = |(t, b): &&(Thing, Block)| (p.0 - b.p.0).abs() < b.h.0 && (p.2 - b.p.2).abs() < b.h.2 && (p.1 - t.p.1).abs() < 0.04;
            rugs.iter().find(below).map_or(p.1, |(t, _)| p.1.max(t.p.1 + PILE))
        };
        let things = level()
            .things
            .iter()
            // garage.rs has its own way with wet paint.
            .filter(|t| !t.item.rides())
            .map(|t| {
                if t.fit != Fit::Stowed || (t.p - holder.p).flat().len() > 1.2 {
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
                    half: b.h,
                    // Marks on a floor are seen at a slant and are gone much sooner.
                    far: if t.item.paint() && t.item.rest() == Rest::Flat { 13. } else { (radius * 75.).clamp(16., if indoors { 24. } else { 75. }) },
                    behind: std::cell::Cell::new((V(1e9, 0., 0.), false)),
                    spot: lamps::Spot::measure(lit.p, lit.h, &around(&holder)),
                    ground: on_rug(t.p),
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
            shade_at: find(b"shadeAt\0"),
            shade_light: find(b"shadeLight\0"),
            shapes,
            bare,
            under: compile(
                "#version 120\nvarying vec4 at;varying float high;void main(){at=gl_MultiTexCoord0;high=gl_Normal.x;gl_Position=ftransform();}",
                include_str!("underneath.frag"),
            ),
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

    /// The model of a piece, for garage.rs. The pictures stay bound for everybody.
    pub fn shape(&self, piece: usize) -> &Mesh {
        &self.shapes[piece]
    }

    /// One thing that is not part of the level's lists, such as a camera on its
    /// bracket. `tilt` leans it forwards, in radians. `glow` is light of its own
    /// that falls on it.
    pub unsafe fn show(&self, g: &Game, camera: &hall::Camera, item: Piece, p: V, turn: f32, tilt: f32, glow: V) {
        if !camera.sees(p, 0.8) || camera.away(p) > 60. {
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

    /// Only the things in `seen`, as a window mirrors them: nearest first, without the soft
    /// shadows below them.
    pub unsafe fn pale(&self, g: &Game, camera: &hall::Camera, seen: &[usize]) {
        glUseProgram(self.program);
        glUniform3f(self.eye, camera.eye.0, camera.eye.1, camera.eye.2);
        glUniform3f(self.stretch, 1., 1., 1.);
        let mut list: Vec<&Placed> = seen.iter().map(|i| &self.things[*i]).filter(|t| !t.thing.item.paint() && camera.sees(t.mid, t.radius)).collect();
        list.sort_by(|a, b| (a.mid - camera.eye).len().total_cmp(&(b.mid - camera.eye).len()));
        for t in list {
            self.slots.set(g, &t.spot.as_ref().map_or_else(|| lamps::at(g, t.mid), |s| s.now(g)));
            let (p, size) = (t.thing.p, t.thing.item.size());
            let hung = matches!(t.thing.item.rest(), Rest::Hung(_) | Rest::Flat) as u8 as f32;
            glUniform4f(self.place, p.0, p.1, p.2, t.thing.turn);
            glUniform4f(self.bulk, size.0, size.1, size.2, hung);
            self.shapes[t.shape].draw();
        }
        glUseProgram(0);
        glTexCoord3f(0., 0., 0.);
    }

    /// Doors that are models (rooms/doorways.rs), as far as they stand open at this moment.
    unsafe fn doors(&self, g: &Game, camera: &hall::Camera) {
        for d in g.doors.iter().filter(|d| looks::doorways::look(d).is_some()) {
            let far = camera.away(d.shut.p);
            if far > 60. || !camera.sees(d.shut.p, 2.6) || far > 6. && screens::hides(camera.eye, d.shut.p, 1.) {
                continue;
            }
            // Light is measured on the side that one sees, as for the other doors in hall.rs.
            let n = if d.shut.h.0 > d.shut.h.2 { Z } else { X };
            let side = (camera.eye - d.shut.p).dot(n).signum();
            self.slots.set(g, &lamps::at(g, d.shut.p + n * (side * 0.45) + V(0., 0.3, 0.)));
            for (piece, p, turn) in looks::doorways::leaves(d) {
                let size = piece.size();
                glUniform4f(self.place, p.0, p.1, p.2, turn);
                glUniform4f(self.bulk, size.0, size.1, size.2, 1.);
                self.shapes[piece as usize].draw();
            }
        }
    }

    pub unsafe fn draw(&self, g: &Game, camera: &hall::Camera, stream: &mut geometry::Stream, legacy: bool) {
        glUseProgram(self.program);
        glUniform3f(self.eye, camera.eye.0, camera.eye.1, camera.eye.2);
        glUniform3f(self.stretch, 1., 1., 1.);
        if looks::doorways::models() {
            self.doors(g, camera);
        }
        let below = camera.eye.1 < -1.;
        let mut seen: Vec<(f32, &Placed)> = self
            .things
            .iter()
            // The ground hides one world from the other, except near stairs.
            .filter(|t| (t.mid.1 < 0.) == below || (t.mid - camera.eye).len() < 22.)
            .map(|t| (camera.away(t.mid), t))
            .filter(|(d, t)| *d < t.far && camera.sees(t.mid, t.radius))
            .filter(|(_, t)| !storeys::hides(camera.eye, t.mid, t.half))
            .filter(|(d, t)| {
                if *d < 6. {
                    return true;
                }
                // Asked again after a short step. Not all of them after the same one.
                let (from, hidden) = t.behind.get();
                if (camera.eye - from).len() < 0.2 + 0.15 * (t.mid.0 * 7. + t.mid.2 * 3.).fract().abs() {
                    return !hidden;
                }
                let hidden = screens::between(camera.eye, t.mid, t.radius) || level::eastside::inside(t.mid) && level::eastside::hides(camera.eye, t.mid, t.radius);
                t.behind.set((camera.eye, hidden));
                !hidden
            })
            .collect();
        // Nearest first, so that hidden pixels are rejected before shading.
        seen.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, t) in &seen {
            let light = t.spot.as_ref().map_or_else(|| lamps::at(g, t.mid), |s| s.now(g));
            self.slots.set(g, &light);
            let (p, size) = (t.thing.p, t.thing.item.size());
            let hung = matches!(t.thing.item.rest(), Rest::Hung(_) | Rest::Flat) as u8 as f32;
            // Paint lets the wall show through: blended, and not in the depth. Without its
            // picture there is nothing to see.
            let paint = t.thing.item.paint();
            if self.bare[t.shape] && (paint || t.thing.item.no_box()) {
                continue;
            }
            if paint {
                glEnable(3042);
                glBlendFunc(770, 771);
                glDepthMask(0);
            }
            glUniform4f(self.place, p.0, p.1, p.2, t.thing.turn);
            glUniform4f(self.bulk, size.0, size.1, size.2, hung + paint as u8 as f32);
            // A lamp glows between two heights of its own. Paintings have one above them.
            let above = lamp_on(g, t);
            if above {
                glUniform4f(self.bulk, size.0, size.1, size.2, 3.);
            }
            let shine = if above { Some((0., 0., PICTURE_LAMP * 1.1)) } else { t.thing.item.shine().filter(|_| powered(g, t)) };
            if let Some((low, high, mut c)) = shine {
                // A sign without its picture would be a white slab of light.
                if self.bare[t.shape] && low < 0. {
                    c = c * 0.08;
                }
                glUniform2f(self.shade_at, low, high);
                glUniform3f(self.shade_light, c.0, c.1, c.2);
            }
            self.shapes[t.shape].draw();
            if shine.is_some() {
                glUniform3f(self.shade_light, 0., 0., 0.);
            }
            if paint {
                glDepthMask(1);
                glDisable(3042);
            }
        }
        // A soft shadow where each of them touches the ground. There are hundreds in the street,
        // and one call for all of them costs the processor hardly more than one of them did.
        glEnable(3042);
        glBlendFunc(770, 771);
        glDepthMask(0);
        for (_, t) in seen.iter().filter(|(d, _)| *d < 30.) {
            let shadowless = t.thing.item.airy() || (self.bare[t.shape] && t.thing.item.no_box());
            if matches!(t.thing.item.rest(), Rest::Hung(_) | Rest::Flat) || shadowless {
                continue;
            }
            let (p, size, (s, c)) = (t.thing.p, t.thing.item.size(), t.thing.turn.sin_cos());
            let (x, z) = ((size.0 + 0.3) * 0.5, (size.2 + 0.3) * 0.5);
            stream.batch.normal(size.1, 0., 0.);
            for (x, z) in [(-x, -z), (-x, z), (x, z), (x, -z)] {
                stream.batch.tag([x, z, size.0, size.2]);
                stream.batch.vertex(V(p.0 + c * x + s * z, t.ground + 0.007, p.2 + c * z - s * x));
            }
        }
        stream.batch.normal(0., 1., 0.);
        stream.batch.tex(0., 0., 0.);
        glUseProgram(self.under);
        stream.flush(legacy);
        glUseProgram(self.program);
        // And the light of the little lamps on the wall around the paintings: what is there
        // already, times one and a bit.
        glBlendFunc(774, 1);
        glUniform3f(self.shade_light, PICTURE_LAMP.0, PICTURE_LAMP.1, PICTURE_LAMP.2);
        for (_, t) in seen.iter().filter(|(d, t)| *d < 40. && lamp_on(g, t)) {
            let (size, turn) = (t.thing.item.size(), t.thing.turn);
            let p = t.thing.p + V(turn.sin(), 0., turn.cos()) * 0.004;
            glUniform4f(self.place, p.0, p.1, p.2, turn);
            glUniform4f(self.bulk, size.0, size.1, size.2, 0.);
            glUniform3f(self.stretch, size.0 + 1.4, size.1 + 1.2, 1.);
            self.halo.draw();
        }
        glUniform3f(self.shade_light, 0., 0., 0.);
        glDepthMask(1);
        glDisable(3042);
        glUseProgram(0);
        glTexCoord3f(0., 0., 0.);
    }
}

/// Colour of the lamps above the paintings (fittings.rs builds the lamps).
const PICTURE_LAMP: V = V(1., 0.68, 0.36);
fn lamp_on(g: &Game, t: &Placed) -> bool {
    t.thing.item.framed() && powered(g, t)
}
/// Is there power where this thing stands?
fn powered(g: &Game, t: &Placed) -> bool {
    g.power[hall::circuit(t.mid + Y * 0.1, 1.) as usize]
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
/// A box of the right size. Paint and stains have none, without their picture they are not there.
fn stand_in(b: &mut Batch, piece: Piece) {
    if piece.paint() {
        return;
    }
    b.tag([0.5, 0.5, 1000., 1.]);
    let mut size = piece.size();
    if piece.set() && size.1 < 1. {
        // Many small things with air between them. A sheet of paper says it better than a box.
        size = V(size.0 * 0.5, 0.012, size.2 * 0.5);
    }
    let middle = match piece.rest() {
        Rest::Hung(_) => Z * (size.2 * 0.5),
        _ => Y * (size.1 * 0.5),
    };
    box_faces(b, middle, size * 0.98);
}
