//! Drinking glasses that one can see through: tumblers and glasses on a stem, full or empty.
//!
//! What is in them is as solid as a table. The glass itself is not: like the panes of a window it
//! is drawn over the finished picture, or it would hide what stands behind it. So it does not go
//! into the walls and furniture of its room, but into small meshes of its own (`Builder::clear`).
//! hall.frag shows them by their edges, where one looks through more of the glass, and by the
//! lamps that are mirrored in them.
use super::*;
use carpenter::{plain, Bench};
use fittings::{Cell, Key, Paint, CHUNK};
use std::collections::HashMap;

/// The kind of surface, for hall.frag. The gloss says how thick the glass is, 0 to 1.
pub const VESSEL: f32 = 39.;
const WALL: Paint = Paint(VESSEL, 0xffffff, 0.06);
const RIM: Paint = Paint(VESSEL, 0xffffff, 0.55);
const FOOT: Paint = Paint(VESSEL, 0xffffff, 0.30);
/// Nobody can make out a glass from further away.
const REACH: f32 = 15.;

/// Everything that `make` builds is made of clear glass.
fn blown(k: &mut Bench, make: impl FnOnce(&mut Bench)) {
    let room = std::mem::take(k.b);
    make(k);
    let made = std::mem::replace(k.b, room);
    for (key, new) in made.cells {
        match k.b.clear.get_mut(&key) {
            None => drop(k.b.clear.insert(key, new)),
            Some(all) => {
                all.batch.append(new.batch, V(0., 0., 0.));
                all.low = V(all.low.0.min(new.low.0), all.low.1.min(new.low.1), all.low.2.min(new.low.2));
                all.high = V(all.high.0.max(new.high.0), all.high.1.max(new.high.1), all.high.2.max(new.high.2));
            }
        }
    }
}

/// The top of a drink: level, and at the edge it climbs up the glass a little. It is turned
/// apart from the rest, because a lathe rounds every corner, and wine is no dome.
fn surface(k: &mut Bench, foot: V, r: f32, y: f32, paint: Paint) {
    k.lathe(foot, &[(r, y + 0.0009), (r - 0.0012, y), (0., y)], paint, 22);
}

/// A tumbler, with something in it if `full` is more than 0.
pub fn tumbler(k: &mut Bench, foot: V, full: f32) {
    if full > 0. {
        let (y, r, whisky) = (0.014 + 0.05 * full, 0.0330 + 0.0022 * full, plain(0x4a2006, 0.10));
        k.lathe(foot, &[(0., 0.0132), (0.0318, 0.0140), (r, y + 0.0009)], whisky, 22);
        surface(k, foot, r, y, whisky);
    }
    blown(k, |k| {
        k.lathe(foot, &[(0.030, 0.0004), (0.034, 0.004), (0.038, 0.087)], WALL, 24);
        k.lathe(foot, &[(0.0338, 0.0035), (0.0346, 0.0052), (0.0349, 0.0120)], FOOT, 24);
        k.lathe(foot, &[(0., 0.0122), (0.032, 0.0128)], FOOT, 24);
        k.lathe(foot, &[(0.0382, 0.0862), (0.0372, 0.0880), (0.0358, 0.0864)], RIM, 24);
    });
}

/// A glass on a stem. Hanging ones are built with a `Bench` that stands on its head.
pub fn goblet(k: &mut Bench, foot: V, full: f32) {
    if full > 0. {
        let (y, wine) = (0.112 + 0.036 * full, plain(0x24060a, 0.08));
        k.lathe(foot, &[(0., 0.0985), (0.0110, 0.0990), (0.0322, 0.1185), (0.0378, y + 0.0009)], wine, 22);
        surface(k, foot, 0.0378, y, wine);
    }
    blown(k, |k| {
        let bowl = [(0.0045, 0.086), (0.012, 0.094), (0.024, 0.105), (0.034, 0.118), (0.0392, 0.134), (0.040, 0.150), (0.0386, 0.172), (0.036, 0.195)];
        k.lathe(foot, &bowl, WALL, 24);
        k.lathe(foot, &[(0.0362, 0.1940), (0.0352, 0.1957), (0.0340, 0.1942)], RIM, 24);
        k.lathe(foot, &[(0.009, 0.0060), (0.0050, 0.012), (0.0036, 0.028), (0.0034, 0.060), (0.0045, 0.086)], FOOT, 10);
        k.lathe(foot, &[(0.0335, 0.0026), (0.020, 0.0040), (0.009, 0.0060)], WALL, 24);
        k.lathe(foot, &[(0.0340, 0.0004), (0.0343, 0.0014), (0.0335, 0.0026)], RIM, 24);
    });
}

/// All glasses of the building on the graphics card, one mesh for each piece of a room.
pub struct Glasses(Vec<(V, f32, Mesh)>);

impl Glasses {
    pub unsafe fn load(legacy: bool, cells: HashMap<Key, Cell>) -> Self {
        let mesh = |c: Cell| ((c.low + c.high) * 0.5, (c.high - c.low).len() * 0.5, Mesh::build(legacy, |b| *b = c.batch));
        Self(cells.into_values().map(mesh).collect())
    }
    /// Those that can be seen from here, with the middle of each for the choice of its lamps.
    pub fn near<'a>(&'a self, camera: &'a hall::Camera) -> impl Iterator<Item = (V, &'a Mesh)> {
        self.0
            .iter()
            .filter(|(mid, r, _)| (*mid - camera.eye).len() < REACH + r.min(CHUNK) && camera.sees(*mid, *r))
            .filter(|(mid, r, _)| !storeys::hides(camera.eye, *mid, V(*r, *r, *r)))
            .map(|(mid, _, mesh)| (*mid, mesh))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fittings::Builder;

    #[test]
    fn the_wine_is_solid_and_the_glass_around_it_is_clear() {
        let place = V(8.4, 25.75, -51.);
        let mut b = Builder::default();
        b.fine = true;
        goblet(&mut Bench::new(&mut b, place, 0.), V(0., 0., 0.), 0.);
        tumbler(&mut Bench::new(&mut b, place, 0.), V(0.2, 0., 0.), 0.);
        assert!(b.cells.is_empty(), "an empty glass left something solid behind");
        assert_eq!(b.clear.len(), 1, "two glasses on one table are one mesh");
        let empty = b.clear.values().next().unwrap().batch.count();
        goblet(&mut Bench::new(&mut b, place, 0.), V(0.4, 0., 0.), 0.7);
        assert_eq!(b.cells.len(), 1, "the wine is missing");
        let all = b.clear.values().next().unwrap();
        assert!(all.batch.count() > empty, "the third glass is missing");
        assert!(all.patches.is_empty(), "glass has no place on the lightmap");
        assert!(all.high.0 - all.low.0 > 0.4, "the mesh does not know how wide it is");
        assert!(b.fine, "what is built next lost its mark");
    }
}
