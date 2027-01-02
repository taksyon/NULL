//! Market Row: the houses between the approach and the night market, x 5.5 to 21,
//! z -18 to 18. Narrow houses that grew over each other above small shops.
//!
//! Five houses climb northwards, 4 m at a time, so that their roofs are a staircase for
//! whoever can Glitch. Between them and through them lead five ways from the street to
//! the market, and a gallery at 4 m joins them all:
//!
//! ```text
//!   x 5.5   8        13.5   18.3 20       roof    street level            at 4 m
//!  z 18  ==stair up==>
//!        +-----------+------------+    A   4 / 8   LONG NIGHT NOODLES      terrace, the cook's flat
//!     11 +-----------+   yard     |                (front and back door)
//!      8 ........ Fish Lane .......                open alley              bridges at both ends
//!        +------------------------+    B   8       Lantern Arcade          hallway
//!        |::::::::: arcade :::::::|                (covered way)
//!        |  pawnbroker  |         |    C   12      pawnbroker              capsule hotel
//!   -1.4 +------------------------+
//!     -4 ........ Ladder Lane .....                open alley              bridges at both ends
//!        |  clinic      |         |    D   8 / 16  second-hand implants    closed flats
//!  -10.6 +------------------------+
//!        ::::::: back passage :::::    E   20      covered, 2 m wide       terrace, stair to 8 m
//!    -17 +------------------------+
//!          <==stair down==
//! ```
//! West of house E the passage along the terrace leads to the forecourt. The gallery runs
//! along the street (x 6.5 to 8.3), a balcony along the market (x 18.3 to 20), and two
//! hallways join the two.
//!
//! This file says what is solid, where the lamps are and who is here. eastfront.rs draws
//! the details.
use super::*;

/// The gallery: from the railing to the front doors.
pub const GALLERY: [f32; 2] = [6.5, 8.3];
/// The balcony on the side of the market.
pub const BALCONY: [f32; 2] = [18.3, 20.];
/// Walking height of the gallery, and thickness of every floor.
pub const UP: f32 = 4.;
const SLAB: f32 = 0.3;
/// Thickness of outer walls.
const T: f32 = 0.25;

/// A place with a roof over it: inner faces of its walls, its floor and its ceiling.
pub struct Room {
    pub name: &'static str,
    pub area: Rect,
    pub y: (f32, f32),
    /// How much rain and wind get in.
    open: f32,
    echo: f32,
}
const fn room(name: &'static str, area: Rect, floor: f32, open: f32, echo: f32) -> Room {
    Room { name, area, y: (floor, floor + 4. - SLAB), open, echo }
}
pub const DINER: usize = 0;
pub const KITCHEN: usize = 1;
pub const ARCADE: usize = 2;
pub const PAWN: usize = 3;
pub const CLINIC: usize = 4;
pub const PASSAGE: usize = 5;
pub const COOK: usize = 6;
pub const HOTEL: usize = 7;
pub const HALL: usize = 8;
pub const REPAIR: usize = 9;
pub const ROOMS: [Room; 10] = [
    room("LONG NIGHT NOODLES", [6.75, 13.25, 11.25, 16.75], 0., 0.1, 0.25),
    room("LONG NIGHT NOODLES", [13.25, 19.75, 13.63, 16.75], 0., 0.1, 0.25),
    room("LANTERN ARCADE", [7.6, 20., 3., 7.75], 0., 0.3, 0.55),
    room("PAWNBROKER", [7.85, 15.55, -1.15, 2.75], 0., 0.05, 0.2),
    room("SECOND-HAND CLINIC", [7.25, 14.5, -10.35, -4.25], 0., 0.05, 0.3),
    room("BACK PASSAGE", [8.1, 20., -12.6, -10.6], 0., 0.3, 0.55),
    room("THE COOK'S FLAT", [13.75, 19.75, 13.63, 16.75], UP, 0.05, 0.2),
    room("CAPSULE HOTEL", [8.55, 15.3, -1.15, 2.65], UP, 0.05, 0.25),
    room("MARKET ROW", [8.3, 18.3, 2.9, 4.9], UP, 0.3, 0.45),
    room("STALL REPAIR", [15.9, 17.7, 0.5, 3.], 0., 0.05, 0.15),
];
/// Furniture that eastfront.rs draws. The boxes here are what one bumps into.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fit { Counter, Bar, Fridge, Table, Stove, Sink, Freezer, Game, Cage, Display, Glass, Shelf, Limbs, Desk, Tank, Cooler, Skylight, Boards, Bins }
/// Each with its lowest and highest corner.
pub const FITTED: [(Fit, V, V); 30] = [
    // The diner and its kitchen.
    (Fit::Counter, V(7.7, 0., 15.), V(11., 1.04, 15.55)),
    (Fit::Bar, V(7.6, 0., 16.42), V(9.58, 0.9, 16.75)),
    (Fit::Fridge, V(11.9, 0., 16.05), V(12.7, 1.95, 16.75)),
    (Fit::Table, V(7.3, 0., 11.35), V(8., 0.74, 11.95)),
    (Fit::Table, V(12.3, 0., 11.6), V(13., 0.74, 12.2)),
    (Fit::Stove, V(14.2, 0., 13.63), V(17.4, 0.92, 14.33)),
    (Fit::Sink, V(17.9, 0., 13.63), V(19.1, 0.9, 14.23)),
    (Fit::Freezer, V(17.5, 0., 16.1), V(18.8, 0.88, 16.75)),
    // Where fruit is sold, in front of a closed shop in the market.
    (Fit::Boards, V(20.12, 0., -0.86), V(21.06, 0.36, 1.54)),
    // Two machines in the second niche of the arcade.
    (Fit::Game, V(15.45, 0., 6.98), V(16.15, 1.85, 7.75)),
    (Fit::Game, V(16.55, 0., 6.98), V(17.25, 1.85, 7.75)),
    // Whoever repairs things has a wall full of small drawers.
    (Fit::Bins, V(15.9, 0., 1.35), V(16.12, 2.3, 2.8)),
    // The pawnbroker.
    (Fit::Cage, V(9.5, 0., -1.15), V(10.1, 1.02, 1.3)),
    (Fit::Display, V(7.85, 0., -0.5), V(8.3, 0.75, 2.1)),
    (Fit::Display, V(9.2, 0., 2.4), V(11.2, 0.72, 2.75)),
    (Fit::Glass, V(12.7, 0., -1.15), V(14.2, 1., -0.6)),
    (Fit::Shelf, V(15.02, 0., -0.9), V(15.55, 2.05, 2.4)),
    // The clinic.
    (Fit::Desk, V(9.2, 0., -7.3), V(9.8, 1.02, -4.9)),
    (Fit::Limbs, V(9.2, 0., -10.35), V(11.6, 2., -9.85)),
    // On the roofs.
    // The washroom of the hotel, below the window.
    (Fit::Sink, V(14., UP, -1.15), V(15.25, UP + 0.88, -0.6)),
    (Fit::Tank, V(10.6, 12., -0.6), V(12.4, 14.2, 1.2)),
    (Fit::Cooler, V(15.4, 12., -0.9), V(17.4, 13.1, 0.3)),
    (Fit::Cooler, V(16., 16., -7.4), V(17.8, 17.2, -5.6)),
    (Fit::Cooler, V(7., 20., -13.), V(8.4, 21.1, -11.2)),
    (Fit::Cooler, V(16.6, 8., 14.4), V(18.6, 9.1, 16.)),
    (Fit::Cooler, V(9.4, 8., -10.2), V(11.4, 9., -9.)),
    (Fit::Tank, V(17.6, 8., 6.), V(19., 9.9, 7.4)),
    (Fit::Skylight, V(15.2, 8., 14.1), V(16.3, 8.3, 15.5)),
    (Fit::Skylight, V(13.4, 16., -6.6), V(14.6, 16.3, -5.2)),
    (Fit::Skylight, V(7.3, 20., -15.7), V(8.6, 20.3, -14.1)),
];
/// The hoods of old chimneys on the roofs: where they stand, and how tall they are.
pub const HOODS: [(V, f32); 11] = [
    (V(14.2, 12., 2.), 0.7), (V(14.6, 12., 1.7), 0.5), (V(8.4, 12., 2.1), 0.6), (V(17.4, 16., -9.6), 0.8), (V(13., 16., -4.6), 0.5),
    (V(12.4, 20., -15.6), 0.9), (V(11.9, 20., -15.8), 0.6), (V(18.9, 8., 14.3), 0.6), (V(14.3, 8., 15.9), 0.7), (V(7.3, 8., -5.3), 0.6),
    (V(17.2, 8., 7.2), 0.5),
];
/// What can be heard in and on the houses, and how loud (listen.rs).
pub fn hums() -> Vec<(V, audio::Hum, f32)> {
    use audio::Hum::*;
    let mut out = vec![
        // The kitchen: its hood, soup on the stove, the tap, the chest with the fish in it.
        (V(15.8, 2.6, 14.), Fan, 0.32),
        (V(15.4, 1.1, 14.), Steam, 0.1),
        (V(18.5, 1., 13.9), Water, 0.14),
        (V(18.1, 0.6, 16.4), Transformer, 0.2),
        // The fridge behind the bar, and the two machines in the arcade.
        (V(12.3, 1.2, 16.4), Transformer, 0.18),
        (V(16.35, 1.3, 7.3), Neon, 0.35),
        // The strip lights of the pawnbroker and of the clinic.
        (V(12., 3.2, 0.8), Neon, 0.2),
        (V(10.4, 3.2, -8.), Neon, 0.22),
        // The cook's television, which is never switched off, the tube above a door in the
        // hallway, and water that finds its way into the back passage.
        (V(17.4, UP + 0.5, 14.1), Neon, 0.12),
        (V(10.6, UP + 2.2, 4.7), Neon, 0.16),
        (V(14.2, 0.1, -11.4), Water, 0.15),
        // The tube above the bench of the repair shop.
        (V(16.8, 2.4, 1.4), Neon, 0.2),
        // Air for ten sleepers.
        (V(11.2, UP + 3.2, 1.9), Fan, 0.25),
    ];
    // The machines on the roofs.
    out.extend(FITTED.iter().filter(|f| f.0 == Fit::Cooler).map(|f| ((f.1 + f.2) * 0.5, Fan, 0.4)));
    out
}
/// The sleepers of the capsule hotel, two rows of five: inner space of each.
pub const CAPSULES: [(V, V); 10] = {
    let mut all = [(O, O); 10];
    let mut i = 0;
    while i < 10 {
        let (x, y) = (8.6 + 1.04 * (i % 5) as f32, UP + 0.1 + 1.15 * (i / 5) as f32);
        all[i] = (V(x + 0.025, y, -1.15), V(x + 1.015, y + 1.1, 0.85));
        i += 1;
    }
    all
};
/// Numbers of those that are locked from the inside.
pub const CAPSULE_SHUT: [usize; 4] = [1, 4, 5, 8];
/// The boards between them.
pub fn capsule_boards() -> Vec<(V, V)> {
    let (x0, x1, z0, z1) = (8.6, 8.6 + 1.04 * 5., -1.15, 0.85);
    let mut out: Vec<(V, V)> = (0..3).map(|k| UP + 0.05 + 1.15 * k as f32).map(|y| (V(x0, y, z0), V(x1, y + 0.05, z1))).collect();
    for i in 0..=5 {
        let x = (x0 + 1.04 * i as f32).clamp(x0 + 0.025, x1 - 0.025);
        for k in 0..2 {
            let y = UP + 0.1 + 1.15 * k as f32;
            out.push((V(x - 0.025, y, z0), V(x + 0.025, y + 1.1, z1)));
        }
    }
    out
}
/// Washing lines, from end to end.
pub const LINES: [(V, V); 7] = [
    (V(12.6, 6.6, 8.), V(13.8, 6.6, 13.4)),
    (V(15., 6.9, 8.), V(15., 6.9, 13.4)),
    (V(9.8, 6.3, -1.4), V(9.8, 6.3, -4.)),
    (V(12.9, 6.6, -1.4), V(12.9, 6.6, -4.)),
    (V(14.4, 6., -11.3), V(14.4, 6., -16.6)),
    (V(8.6, 10.1, 4.2), V(13.2, 10.1, 4.2)),
    (V(7., 10., -5.2), V(12., 10., -5.2)),
];
impl Room {
    pub fn holds(&self, p: V) -> bool {
        let [a, b, c, d] = self.area;
        p.0 > a && p.0 < b && p.2 > c && p.2 < d && p.1 > self.y.0 - 0.1 && p.1 < self.y.1 + 0.05
    }
}

/// How far above the ground the shutter of the parts store got stuck.
/// Just enough to crawl below it, in and out again.
pub const STUCK: f32 = 1.12;

/// Which room is this in?
pub fn room_at(p: V) -> Option<usize> {
    ROOMS.iter().position(|r| r.holds(p))
}
/// The walls, floors and roofs of the houses, for `hides`. They never move.
static SOLID: std::sync::OnceLock<Vec<Block>> = std::sync::OnceLock::new();
/// Do the walls of the houses hide something of this size? Looks past it on all sides, by
/// more than the eye moves until somebody asks again, so that nothing turns up late.
pub fn hides(eye: V, p: V, radius: f32) -> bool {
    let walls = SOLID.get().map_or(&[][..], |w| w);
    let to = (p - eye).flat();
    let side = V(-to.2, 0., to.0).unit() * (radius + 0.4);
    let up = Y * (radius + 0.3);
    [O, side, side * -1., up, side + up * 0.7, up * 0.7 - side].iter().all(|q| !clear(walls, eye, p + *q))
}

/// Is this point in, on or right in front of the houses? They paint their own walls.
pub fn inside(p: V) -> bool {
    p.0 > 5.45 && p.0 < 21. && p.2 > -18.6 && p.2 < 18.6 && p.1 > -0.3 && p.1 < 24.
}
/// Height of whatever a lamp at this point can hang from.
pub fn ceiling(p: V) -> f32 {
    ((p.1 / 4.).floor() + 1.) * 4. - SLAB
}

pub fn build(l: &mut Level) {
    // The first zone that holds a point counts, so the rooms come before the street.
    for (i, r) in ROOMS.iter().enumerate() {
        let [a, b, c, d] = r.area;
        let zone = Zone { name: r.name, min: V(a, r.y.0 - 0.3, c), max: V(b, r.y.1 + 0.1, d), echo: r.echo, open: r.open };
        l.zones.insert(i, zone);
    }
    noodles(l);
    arcade(l);
    clinic(l);
    corner(l);
    gallery(l);
    fit_out(l);
    light(l);
    loot(l);
    let big = |b: &&Block| !b.kind.clear() && b.kind.floor() && inside(b.p) && b.h.0.max(b.h.2) > 0.9;
    SOLID.get_or_init(|| l.w.iter().filter(big).copied().collect());
}

/// House A: the noodle kitchen, a terrace on its front half, and the cook's flat on top of
/// the back half.
fn noodles(l: &mut Level) {
    use Kind::*;
    let c = Circuit::Street;
    let low = (0., UP - SLAB);
    let high = (UP, 2. * UP - SLAB);
    l.wall(Brick, X, 16.875, (6.5, 20.), low, T, c, &[]);
    l.wall(Brick, X, 11.125, (6.5, 13.5), low, T, c, &[gap(10., 1.5, 2.5)]);
    // The door, and next to it the hatch where the street eats standing up.
    let hatch = Hole { at: 16.05, w: 1.2, sill: 1.05, h: 1.35, fill: Fill::Open };
    l.wall(Brick, Z, 6.625, (11.25, 16.75), low, T, c, &[gap(13., 1.5, 2.5), hatch]);
    l.wall(Panel, Z, 13.375, (11.25, 16.75), low, T, c, &[gap(15., 1.7, 2.5)]);
    l.wall(Brick, X, 13.515, (13.5, 20.), low, 0.23, c, &[window(16.4, 1.6, 1.5, 0.9)]);
    l.wall(Brick, Z, 19.875, (13.63, 16.75), low, T, c, &[gap(15., 1.5, 2.5)]);
    for r in [DINER, KITCHEN] {
        l.slab(Tile, ROOMS[r].area, 0.015, 0.015, &[]);
    }
    l.slab(Concrete, [6.5, 13.5, 11., 17.], UP, SLAB, &[]);
    l.slab(Concrete, [13.5, 20., 13.4, 17.], UP, SLAB, &[]);
    // A deck for flour and folding chairs, right below the ceiling.
    l.solid(Wood, V(11.4, 2.3, 11.25), V(13.25, 2.4, 13.5));

    // The cook lives above the stove, where it is warm.
    l.wall(Brick, X, 16.875, (13.5, 20.), high, T, c, &[]);
    l.wall(Brick, X, 13.515, (13.5, 20.), high, 0.23, c, &[window(15.4, 1.6, 0.9, 1.4), door(19., Lock::Free)]);
    if let Some(d) = l.doors.last_mut() {
        // This one slides the other way, or it would stick out of the house.
        d.slide = d.slide * -1.;
    }
    // Only a curtain towards the terrace. A sliding door would alarm the patrol each time.
    l.wall(Brick, Z, 13.625, (13.63, 16.75), high, T, c, &[gap(14.6, 1.6, 2.5)]);
    let view = Hole { at: 15.2, w: 1.8, sill: 0.8, h: 1.5, fill: Fill::Open };
    l.wall(Brick, Z, 19.875, (13.63, 16.75), high, T, c, &[view]);
    l.slab(Wood, ROOMS[COOK].area, UP + 0.015, 0.015, &[]);
    l.solid(Wood, V(13.75, UP + 2.25, 15.45), V(17.2, UP + 2.35, 16.75));
    l.slab(Concrete, [13.5, 20., 13.4, 17.], 2. * UP, SLAB, &[]);
}

/// Houses B and C: the arcade with its shutters, the pawnbroker, and above them the
/// capsule hotel and flats around a hallway.
fn arcade(l: &mut Level) {
    use Kind::*;
    let c = Circuit::Street;
    let low = (0., UP - SLAB);
    let high = (UP, 2. * UP - SLAB);
    // South side of the arcade: shops that are shut, and two niches between them.
    for (a, b) in [(7.6, 9.), (11.4, 11.65), (13.15, 15.2), (17.6, 20.)] {
        l.solid(Brick, V(a, 0., 6.2), V(b, low.1, 8.));
    }
    // One shutter is stuck half a metre above the ground, and the light behind it is on.
    // Nobody fits through, but there is a store behind it.
    l.solid(Brick, V(11.65, 0., 7.6), V(13.15, low.1, 8.));
    l.solid(Brick, V(11.65, 2.5, 6.2), V(13.15, low.1, 7.6));
    l.solid(Fitting, V(11.6, STUCK, 6.2), V(13.2, 2.5, 6.27));
    l.slab(Tile, [11.65, 13.15, 6.2, 7.6], 0.015, 0.015, &[]);
    for (a, b) in [(9., 11.4), (15.2, 17.6)] {
        l.solid(Brick, V(a, 0., 7.75), V(b, low.1, 8.));
    }
    l.slab(Tile, [7.6, 20., 3., 6.2], 0.015, 0.015, &[]);
    l.slab(Tile, [9., 11.4, 6.2, 7.75], 0.015, 0.015, &[]);
    l.slab(Tile, [15.2, 17.6, 6.2, 7.75], 0.015, 0.015, &[]);
    // The pawnbroker: a window to the street, one to the arcade, a door to each side.
    l.wall(Brick, X, 2.875, (7.6, 15.55), low, T, c, &[window(10.2, 2.4, 0.8, 1.6), gap(13., 1.5, 2.5)]);
    l.wall(Brick, X, -1.275, (7.6, 15.55), low, T, c, &[gap(11., 1.5, 2.4)]);
    l.wall(Brick, Z, 7.725, (-1.15, 2.75), low, T, c, &[window(0.8, 2.6, 0.8, 1.6)]);
    l.slab(Wood, ROOMS[PAWN].area, 0.015, 0.015, &[]);
    // Next to it somebody who repairs things, in a room not much wider than a door.
    l.solid(Brick, V(15.55, 0., -1.4), V(20., low.1, 0.5));
    l.solid(Brick, V(15.55, 0., 0.5), V(15.9, low.1, 3.));
    l.solid(Brick, V(17.7, 0., 0.5), V(20., low.1, 3.));
    l.solid(Brick, V(15.9, 2.55, 0.5), V(17.7, low.1, 3.));
    l.slab(Concrete, ROOMS[REPAIR].area, 0.015, 0.015, &[]);
    // Everything above rests on pillars at the wall. Standing free they would have left a
    // gap behind them that is too narrow to run through.
    for z in [7.86, 6.34, 2.86, -1.26] {
        l.put(Concrete, 7.44, 0., z, V(0.32, low.1, 0.28));
    }
    l.slab(Concrete, [6.5, 20., -1.4, 8.], UP, SLAB, &[]);

    // The capsule hotel, with doors to the gallery and to the hallway.
    let bath = Hole { at: 14.6, w: 1., sill: 0.9, h: 1.4, fill: Fill::Open };
    l.wall(Panel, Z, 8.425, (-1.15, 2.65), high, T, c, &[gap(1.7, 1.5, 2.5)]);
    l.wall(Panel, X, -1.275, (8.3, 15.3), high, T, c, &[bath]);
    l.wall(Panel, X, 2.775, (8.3, 15.3), high, T, c, &[gap(14., 1.5, 2.5)]);
    l.slab(Carpet, ROOMS[HOTEL].area, UP + 0.015, 0.015, &[]);
    // The ten sleepers are in `CAPSULES`. There is room for somebody thin on top of them.
    // Flats that are closed.
    l.solid(Panel, V(15.3, UP, -1.4), V(18.3, high.1, 2.9));
    l.solid(Panel, V(8.3, UP, 4.9), V(18.3, high.1, 8.));
    // The roof of B, which goes on as a walkway next to the third storey of C.
    l.slab(Concrete, [6.9, 20., -1.4, 8.], 2. * UP, SLAB, &[]);
    l.solid(Panel, V(6.9, 2. * UP, -1.4), V(18.3, 3. * UP, 3.2));
    // From the deck above the street to the roof of C.
    l.stack(6., 12., 0., 3., 0.45, 3.);
}

/// House D: the clinic, closed flats, a terrace, and a tower with the ladder on it.
fn clinic(l: &mut Level) {
    use Kind::*;
    let c = Circuit::Street;
    let low = (0., UP - SLAB);
    l.wall(Brick, Z, 7.125, (-10.35, -4.25), low, T, c, &[gap(-9., 1.5, 2.5), window(-6.2, 2.6, 0.9, 1.5)]);
    l.wall(Brick, X, -4.125, (7., 14.5), low, T, c, &[gap(12., 1.5, 2.4)]);
    l.wall(Brick, X, -10.475, (7., 14.5), low, T, c, &[]);
    l.slab(Tile, ROOMS[CLINIC].area, 0.015, 0.015, &[]);
    l.solid(Brick, V(14.5, 0., -10.6), V(20., low.1, -4.));
    l.slab(Concrete, [6.5, 20., -10.6, -4.], UP, SLAB, &[]);
    l.solid(Panel, V(8.3, UP, -10.6), V(18.3, 2. * UP - SLAB, -4.));
    l.slab(Concrete, [6.5, 20., -10.6, -4.], 2. * UP, SLAB, &[]);
    l.solid(Brick, V(12., 2. * UP, -10.6), V(18.3, 4. * UP, -4.));
}

/// House E: the tallest one, over the passage to the forecourt and the one to the market.
fn corner(l: &mut Level) {
    use Kind::*;
    l.solid(Brick, V(8.1, 0., -17.), V(20., UP - SLAB, -12.6));
    l.slab(Tile, ROOMS[PASSAGE].area, 0.015, 0.015, &[]);
    l.slab(Concrete, [5.5, 20., -17., -10.6], UP, SLAB, &[]);
    l.solid(Panel, V(8.3, UP, -17.), V(13.5, 2. * UP - SLAB, -12.6));
    l.slab(Concrete, [6.5, 13.5, -17., -10.6], 2. * UP, SLAB, &[]);
    l.solid(Brick, V(6.5, 2. * UP, -17.), V(13.5, 5. * UP, -10.6));
    // From the terrace with the vault.
    l.stack(6., 20., -14., 3., 0.5, 3.);
}

/// Furniture, planters and washing.
fn fit_out(l: &mut Level) {
    for (_, low, high) in FITTED {
        l.solid(Kind::Fitting, low, high);
    }
    for (low, high) in capsule_boards() {
        l.solid(Kind::Fitting, low, high);
    }
    for (p, tall) in HOODS {
        l.solid(Kind::Fitting, p - V(0.12, 0., 0.12), p + V(0.12, tall + 0.09, 0.12));
    }
    for i in CAPSULE_SHUT {
        let (low, high) = CAPSULES[i];
        l.solid(Kind::Fitting, V(low.0, low.1, high.2 - 0.05), high);
    }
    // Vegetables on the roof of house B, herbs on the terrace of the kitchen.
    for (x, z, y, long) in [(9.6, 7.3, 8., 3.4), (13.4, 5.6, 8., 2.), (9.6, 5.6, 8., 3.4), (11.2, 14.6, 4., 2.2)] {
        l.put(Kind::Planter, x, y, z, V(long, 0.5, 0.8));
    }
    // Sheets hide people from each other, and stop nobody.
    for (x, y, z, wide, tall, along_x) in [
        (13.15, 6.58, 10.3, 1.4, 1.5, false), (15., 6.88, 9.3, 1.5, 1.6, false), (15., 6.88, 11.4, 1.3, 1.4, false),
        (9.8, 6.28, -2.7, 1.5, 1.4, false), (12.9, 6.58, -2.6, 1.4, 1.6, false), (14.4, 5.98, -12.4, 1.3, 1.5, false),
        (14.4, 5.98, -15.8, 1.1, 1.7, false), (9.9, 10.08, 4.2, 1.6, 1.7, true), (11.8, 10.08, 4.2, 1.5, 1.6, true),
        (8.2, 9.98, -5.2, 1.6, 1.6, true), (10.4, 9.98, -5.2, 1.6, 1.7, true),
    ] {
        let h = if along_x { V(wide, tall, 0.04) } else { V(0.04, tall, wide) } * 0.5;
        l.sheets.push(Block { p: V(x, y - tall * 0.5, z), h, kind: Kind::Body });
    }
}

/// Bridges, stairs and railings.
fn gallery(l: &mut Level) {
    use Kind::*;
    let deck = |l: &mut Level, x: [f32; 2], z: [f32; 2], y: f32| {
        l.solid(Grid, V(x[0], y - 0.12, z[0]), V(x[1], y, z[1]));
    };
    deck(l, [6.5, 9.6], [8., 11.], UP);
    deck(l, GALLERY, [-4., -1.4], UP);
    deck(l, BALCONY, [8., 13.4], UP);
    deck(l, BALCONY, [-4., -1.4], UP);
    deck(l, BALCONY, [-4., -1.4], 2. * UP);
    // From the start up to the terrace of the noodle kitchen.
    l.stairs(Grid, V(6.5, 0., 17.7), X, 1.4, 16, 0.25, 0.39);
    l.banister(V(6.5, 0., 17.7), X, Z, 1.4, 16, 0.25, 0.39);
    deck(l, [12.74, 13.8], [17., 18.4], UP);
    // From the yard to the same terrace.
    l.stairs(Grid, V(19.8, 0., 12.7), X * -1., 1.3, 16, 0.25, 0.39375);
    l.banister(V(19.8, 0., 12.7), X * -1., Z * -1., 1.3, 16, 0.25, 0.39375);
    // From the north end down to the forecourt.
    deck(l, [5.5, 8.4], [-18.4, -17.], UP);
    l.stairs(Grid, V(14.64, 0., -17.7), X * -1., 1.4, 16, 0.25, 0.39);
    l.banister(V(14.64, 0., -17.7), X * -1., Z * -1., 1.4, 16, 0.25, 0.39);
    // From the terrace of house E to the roofs.
    l.stairs(Grid, V(19.15, UP, -16.2), Z, 1.6, 16, 0.25, 0.35);
    l.banister(V(19.15, UP, -16.2), Z, X, 1.6, 16, 0.25, 0.35);

    // Railings, each from one point to another. The gaps are places to drop down from.
    let mut rail = |a: (f32, f32), b: (f32, f32), y: f32| {
        let along_x = a.1 == b.1;
        let half = if along_x { V(0., 0., 0.03) } else { V(0.03, 0., 0.) };
        l.solid(Rail, V(a.0, y, a.1) - half, V(b.0, y + 1.1, b.1) + half);
    };
    // Along the street.
    for (a, b) in [(11.1, 15.2), (8., 11.), (4.2, 8.), (-1.4, 2.6), (-4., -1.4), (midway::BRIDGE.1, -4.), (-10.6, -9.6)] {
        rail((6.54, a), (6.54, b), UP);
    }
    rail((9.56, 8.), (9.56, 11.), UP);
    rail((8.26, -4.), (8.26, -1.4), UP);
    // The terrace, and the landing next to it.
    rail((8.6, 16.96), (12.4, 16.96), UP);
    rail((9.7, 11.04), (12.2, 11.04), UP);
    rail((13.76, 17.), (13.76, 18.36), UP);
    rail((12.8, 18.36), (13.76, 18.36), UP);
    // Along the market.
    for (a, b) in [(8., 13.4), (4.9, 8.), (-1.4, 3.), (-4., -1.4), (-9., -4.), (-17., -11.2)] {
        rail((19.96, a), (19.96, b), UP);
    }
    rail((18.34, 8.), (18.34, 13.4), UP);
    rail((18.34, -4.), (18.34, -1.4), UP);
    // The north end.
    rail((5.54, -18.36), (8.4, -18.36), UP);
    rail((5.54, -18.36), (5.54, -17.), UP);
    rail((8.4, -16.96), (18.2, -16.96), UP);
    // The walkway at 8 m.
    for (a, b) in [(-1.4, 3.2), (-4., -1.4), (-10.6, -4.)] {
        rail((19.96, a), (19.96, b), 2. * UP);
    }
    rail((18.34, -4.), (18.34, -1.4), 2. * UP);
    rail((6.94, 3.2), (6.94, 5.6), 2. * UP);
    rail((6.54, -8.), (6.54, -4.), 2. * UP);
}

/// Light of signs, lanterns and fairy lights that eastfront.rs draws: x, y, z, colour,
/// reach, power, flicker.
pub const SIGNS: [(f32, f32, f32, u32, f32, f32, f32); 14] = [
    (5.6, 3.2, 14., 0xff9a50, 8., 0.6, 0.),
    (5.72, 2.4, 12.7, 0xff6a38, 5., 0.35, 0.),
    (7.1, 6., -0.6, 0x4fd8f0, 7., 0.4, 0.),
    (6.3, 2.2, -7.75, 0x5fe0f0, 7., 0.45, 0.),
    (6.3, 9.9, -1.9, 0x50f0a0, 8., 0.35, 0.),
    (5.8, 9.8, -10., 0x5fe0f0, 8., 0.35, 0.),
    (6.7, 3.2, 4.6, 0x5fe0f0, 6., 0.4, 0.),
    (20.7, 2.4, 16.4, 0xff4a38, 6., 0.4, 0.),
    (14.4, 9.7, 8.7, 0x46e0d0, 9., 0.5, 0.),
    (20.7, 10., 2.2, 0x5fe0f0, 8., 0.3, 0.),
    (10., 2.5, 10.4, 0xff7a40, 5.5, 0.45, 0.),
    (16.2, 3.3, 9.9, 0xffe2bc, 7., 0.34, 0.),
    (12.4, 2.7, 3.6, 0x60f0a0, 5., 0.4, 0.),
    (20.7, 3., 5.2, 0x60f0a0, 5., 0.3, 0.),
];
/// Is there a roof above whoever stands here? Then nobody opens an umbrella.
pub fn dry(p: V) -> bool {
    inside(p) && (p.1 > 2. || p.2 > 15.4)
}
/// Is this the light of something that is drawn elsewhere? Then it needs no bulb.
pub fn unseen(p: V) -> bool {
    SIGNS.iter().any(|s| (V(s.0, s.1, s.2) - p).len() < 0.01)
}

/// Bright and dark take turns on purpose: every way has a corner without light.
fn light(l: &mut Level) {
    l.street_lamps(&SIGNS);
    l.street_lamps(&[
        // Ladder Lane, on the side of the market. Its middle stays dark.
        (17.6, 2.7, -3.7, 0xffb060, 6.5, 0.45, 0.7),
        // Along the gallery, and under it at the north end.
        (7.4, 7.2, 6., 0xffb060, 6., 0.42, 0.),
        (7.4, 7.2, -7.6, 0xffa850, 6., 0.4, 0.9),
        (7.4, 7.2, -14.2, 0xffb060, 6., 0.4, 0.),
        (6.8, 3.2, -14.2, 0xff9438, 6.5, 0.42, 0.),
        // The balcony.
        (19.2, 7.2, 2., 0xffb060, 6., 0.4, 0.),
        (19.2, 7.2, -8., 0xffb060, 5.5, 0.35, 0.),
        // Stairs. The first one is a few steps from the start, and has to look like a way up.
        (8.3, 3.58, 17.4, 0xffb469, 6.5, 0.45, 0.),
        (11.6, 3., -17.3, 0xffb469, 6., 0.35, 0.),
        (15.4, 6.5, -14.4, 0xffa850, 7., 0.42, 0.),
    ]);
    // Indoors. The boxes reach past the walls, so that light falls out of the doors.
    let mut lamp = |room: usize, p: (f32, f32, f32), color: u32, reach: f32, power: f32, form: Form, flicker: f32| {
        let r = &ROOMS[room];
        let [a, b, c, d] = r.area;
        l.lamps.push(Lamp {
            p: V(p.0, p.1, p.2),
            color,
            reach,
            power,
            circuit: Circuit::Street,
            min: V(a - 5., r.y.0 - 0.3, c - 5.),
            max: V(b + 5., r.y.1 + 0.2, d + 5.),
            form,
            flicker,
        });
    };
    lamp(DINER, (9.4, 2.3, 14.7), 0xffa050, 7., 0.75, Form::Shade, 0.);
    lamp(KITCHEN, (16.5, 2.9, 15.2), 0xe8e4c8, 7., 0.7, Form::Tube, 0.);
    lamp(ARCADE, (10.1, 2.8, 4.6), 0xff9048, 6., 0.5, Form::Glow, 0.);
    lamp(ARCADE, (14.8, 2.8, 4.6), 0xff6a38, 5.5, 0.32, Form::Glow, 0.);
    lamp(ARCADE, (18.7, 2.8, 4.6), 0xff9048, 5.5, 0.3, Form::Glow, 0.6);
    lamp(ARCADE, (16.35, 1.5, 6.5), 0x58c8f0, 4., 0.35, Form::Glow, 0.);
    lamp(PAWN, (11.8, 2.6, 0.6), 0xffb060, 6., 0.5, Form::Shade, 0.);
    lamp(PAWN, (8.7, 2.6, -0.5), 0x9adf9a, 4.5, 0.35, Form::Shade, 0.);
    lamp(CLINIC, (13.3, 2.25, -8.7), 0xc8fff4, 6., 0.8, Form::Glow, 0.);
    lamp(CLINIC, (10.4, 1.95, -9.55), 0x9ff0f0, 3., 0.6, Form::Glow, 0.);
    lamp(CLINIC, (9.6, 2.9, -6.4), 0xbfe8e0, 6.5, 0.42, Form::Tube, 0.8);
    lamp(PASSAGE, (11., 3., -11.6), 0xff9438, 6., 0.38, Form::Shade, 0.5);
    lamp(PASSAGE, (18., 3., -11.6), 0xffa850, 5.5, 0.3, Form::Shade, 0.);
    lamp(COOK, (16.2, 6.4, 14.5), 0xffa850, 6.5, 0.5, Form::Shade, 0.);
    lamp(HOTEL, (11., 6.9, 1.75), 0xa8c8e0, 6., 0.36, Form::Tube, 0.);
    lamp(HOTEL, (14.8, 6.4, 0.2), 0xffd0a0, 4., 0.35, Form::Shade, 0.);
    lamp(HOTEL, (11.2, 5.1, -0.5), 0xffb878, 3., 0.4, Form::Glow, 0.);
    lamp(HOTEL, (10.1, 6.25, -0.5), 0x9fd8ff, 3., 0.3, Form::Glow, 0.);
    lamp(HALL, (11., 6.9, 3.9), 0xffb060, 6.5, 0.4, Form::Shade, 0.);
    // The repair shop, and what comes out below the shutter opposite.
    lamp(REPAIR, (16.8, 2.2, 1.5), 0xffe0b0, 5., 0.62, Form::Glow, 0.);
    l.lamps.push(Lamp {
        p: V(12.3, 0.95, 7.05),
        color: 0xffc070,
        reach: 3.6,
        power: 0.75,
        circuit: Circuit::Street,
        min: V(11.65, -0.3, 4.4),
        max: V(13.15, STUCK + 0.05, 7.6),
        form: Form::Glow,
        flicker: 0.,
    });
}

fn loot(l: &mut Level) {
    use Item::*;
    for (item, x, y, z, id) in [
        // On the counter, and what is left of a good evening on the terrace.
        (Credits, 10.75, 1.05, 15.25, 0),
        (Credits, 12.9, 4., 11.5, 0),
        // In the kitchen, on the freezer.
        (Supplies, 18.55, 0.9, 16.4, 0),
        // The pawnbroker keeps the good things behind the cage and out of reach.
        (Credits, 8.9, 0., -0.9, 0),
        (Ammo, 15.3, 2.06, 1.9, 0),
        (Note, 9.8, 1.03, -0.75, mission::NOTE_PAWN),
        // One sleeper of the hotel left in a hurry. On top of the others lies a coat.
        (Shard, 11.2, 5.4, -0.3, 0),
        (Cell, 9.1, 6.45, -0.6, 0),
        // The cook's flat.
        (Note, 16.5, UP + 0.8, 15.2, mission::NOTE_COOK),
        // The clinic, next to the arms.
        (Supplies, 14.1, 0., -4.6, 0),
        // The roofs.
        (Intel, 15., 8., 6., 0),
        (Credits, 9.2, 12., 0.4, 0),
        (Credits, 16.9, 16., -5., 0),
    ] {
        l.item(item, x, y, z, id);
    }
}

/// Who lives, works and walks here.
pub fn people(l: &mut Level) {
    use Act::*;
    let mut add = |role, look, route: Vec<Post>| l.cast.push(Spawn { role, look, route });
    // One guard knows every way there is: the lane, the kitchen terrace, the gallery, the
    // hallway, the balcony, and the stairs in the yard.
    add(Role::Guard, Look::Guard, vec![
        post(12., 0., 9.4, 1., 0., 5., Idle),
        post(18., 0., 9.4, 1., 0.3, 7., Alert),
        post(12., 4., 13., -0.2, -1., 5., Idle),
        post(7.4, 4., 4., -1., 0., 7., Alert),
        post(7.4, 4., -8., -1., 0., 5., Idle),
        post(19., 4., -7., 1., 0., 7., Alert),
        post(16., 4., 4., -1., 0., 4., Idle),
        // Past the washing, or he would take the short way through somebody's flat.
        post(8.4, 4., 9.6, 0.3, 1., 3., Idle),
    ]);
    let mut n = 80u8;
    let mut one = |look: Option<Look>, x: f32, y: f32, z: f32, fx: f32, fz: f32, act: Act| {
        n += 1;
        add(Role::Civilian, look.unwrap_or(Look::Civilian(n)), vec![post(x, y, z, fx, fz, 90., act)]);
    };
    // Long Night Noodles: the cook, two who eat, one who eats outside.
    one(None, 9.3, 0.02, 16.08, 0., -1., Work);
    one(None, 8.3, 0.02, 14.1, 0., 1., Sit);
    one(None, 10.3, 0.02, 14.1, 0., 1., Sit);
    one(None, 6., 0., 16.05, 1., 0., Idle);
    // The arcade: a shopkeeper with nothing left to sell, and somebody with a high score.
    one(None, 13.4, 0.02, 5.2, 0., -1., Sit);
    one(None, 15.8, 0.02, 6.55, 0., 1., Work);
    // The pawnbroker, and somebody who has come to that point.
    one(Some(Look::Executive(6)), 9.05, 0.02, 0.3, 1., 0., Work);
    one(None, 10.6, 0.02, 0.4, -1., 0., Talk);
    // The clinic: who waits, and who should not have waited.
    one(None, 8.4, 0.02, -5.3, 1., 0., Sit);
    one(None, 13.4, 0.02, -7.5, 0., 1., Sit);
    // Upstairs: plants, a cigarette, tomatoes.
    one(None, 7.4, 4., 6.6, 1., 0.2, Idle);
    one(None, 19.3, 4., -6., 1., 0.2, Idle);
    one(None, 11.3, 8., 6.5, -0.2, 1., Work);
    one(None, 14.8, 4., -13.7, 1., 0., Sit);
    // Two of them have more than one thing to do.
    let mut walks = |look, route| add(Role::Civilian, look, route);
    walks(Look::Civilian(99), vec![
        post(15.6, 0.02, 14.75, 0., -1., 25., Work),
        post(18.4, 0.02, 14.65, 0., -1., 12., Work),
        post(18., 0.02, 15.7, 0., 1., 8., Work),
    ]);
    walks(Look::Scientist(8), vec![
        post(12.4, 0.02, -8.8, 1., 0., 25., Work),
        post(10.4, 0.02, -9.4, 0., -1., 9., Idle),
        post(10.3, 0.02, -6., -1., 0., 12., Work),
    ]);
}

/// Furniture and small things. See clutter.rs for how the lists work.
pub fn furnish(l: &mut Level) {
    use crate::clutter::{put, Piece::*, Thing};
    const S: f32 = 0.;
    const E: f32 = 90.;
    const N: f32 = 180.;
    const W: f32 = -90.;
    // The repair shop: a bench below a lamp, parts up to the ceiling, and a stool that is still warm.
    put(l, 0., &[(Workbench, 16.85, 0.9, S), (Partsrack, 17.4, 1.95, W), (Stool, 16.72, 1.72, 0.), (Television, 16.55, 2.62, 60.), (Notices, 14.84, 3.05, S)]);
    put(l, 0., &[(Crate, 12.75, 7.2, 5.), (Crate, 12.75, 7.2, -8.), (Boots, 12.3, 6.8, 25.), (Carton, 11.93, 7.3, 80.), (Jerrycan, 12.33, 7.42, 96.)]);
    // In front of the houses, under the gallery.
    put(l, 0., &[
        (Plants, 6.62, -6.62, W), (Plants, 7.24, 1.35, W), (Letterboxes, 12.75, 17.06, S), (Bells, 19.45, 17.06, S),
        (Dustbin, -5.93, 0.98, E), (Meters, -6.4, -0.52, E), (Curfew, 6.1, -4.6, W),
        (Potplant, 6.55, -5.2, 40.), (Crate, 7.2, -0.8, 85.), (Crate, 7.2, -0.8, 95.), (Bag, 7.15, 5.9, 60.),
        (Missing, 7.3, 6.9, W),
    ]);
    // Fish Lane and the yard: what a kitchen throws away.
    put(l, 0., &[
        (Dustbin, 14.66, 8.58, S), (Greens, 8.2, 10.6, N), (Gasbottles, 11.32, 10.8, N), (Crate, 12.7, 10.75, 90.), (Crate, 12.7, 10.75, 99.),
        (Cardboard, 15.9, 8.2, S), (Empties, 17.3, 8.5, S),
        (Propane, 19.6, 11.6, 0.), (Propane, 19.2, 11.75, 0.), (Handtruck, 18.4, 8.5, S), (Tyre, 19.4, 8.4, 30.),
        (Crate, 14.2, 12.6, 5.), (Crate, 14.2, 12.6, 15.), (Crate, 14.8, 12.8, 80.), (Rat, 12.5, 8.3, 70.),
        (Recall, 10.7, 8., S), (ForgetMore, 11.4, 8., S),
    ]);
    // The menu once more, for whoever sits at the counter.
    l.things.push(Thing { item: Slats, p: V(8.47, 2.84, 16.746), turn: std::f32::consts::PI, fit: clutter::Fit::Stowed });
    // The bins themselves are solid, the bags around them are not.
    l.put(Kind::Prop, -6.0, 0., 1.03, V(0.54, 0.95, 0.54));
    l.put(Kind::Prop, 14.61, 0., 8.51, V(0.54, 0.95, 0.54));
    // Its front: the menu on slats of wood, sauces at the hatch, umbrellas of the guests.
    put(l, 0., &[(Slats, 6.4, 14.6, W), (Umbrellas, 6.24, 13.93, 40.), (Oldnotices, 7.48, 17.06, S)]);
    // Long Night Noodles.
    put(l, 0., &[
        (Barstool, 8.3, 14.6, S), (Barstool, 9.3, 14.6, 20.), (Barstool, 10.3, 14.6, S),
        (Stool, 7.65, 12.2, 0.), (Stool, 8.35, 11.6, 0.), (Stool, 12.65, 12.5, 0.), (Stool, 11.95, 11.9, 0.),
        (Register, 7.93, 15.3, N), (Sauces, 8.62, 15.36, 176.), (Sauces, 9.7, 15.38, 185.), (Meal, 10.3, 15.2, 172.), (Meal, 8.42, 15.12, 184.), (Thermos, 9.2, 15.42, 0.),
        (Bowls, 8.15, 16.56, N), (Boombox, 9.1, 16.6, N), (Range, 10.41, 16.4, N), (Pantry, 8.56, 16.4, N), (Ladles, 10.41, 16.4, N),
        (Sauces, 7.62, 11.48, 90.), (Meal, 12.66, 11.92, 60.), (Umbrellas, 7.12, 13.75, 0.),
        (Potplant, 7.15, 14.4, 0.), (LostCat, 13.25, 13.2, W), (Clock, 13.25, 16.3, W),
    ]);
    // The kitchen.
    put(l, 0., &[
        (Shelves, 14.4, 16.4, N), (Shelves, 15.6, 16.4, N), (Kettle, 14.6, 13.95, 200.), (Carton, 16.8, 16.4, 85.),
        (Crate, 19.3, 16.4, 5.), (Crate, 19.3, 16.4, 12.), (Propane, 17.65, 13.9, 0.), (Extinguisher, 19.6, 14., W),
        (Boots, 13.8, 14., 20.),
    ]);
    // The deck over the diner. Everybody in the row is looking for that cat.
    put(l, 2.4, &[(Carton, 12.95, 11.5, 5.), (Carton, 12.95, 12.05, 85.), (Carton, 12.9, 11.75, 60.), (Cat, 12.2, 13.2, -160.), (Pillows, 12.6, 12.75, 0.)]);
    // The arcade.
    put(l, 0., &[
        (Payphone, 10.95, 7.6, N), (Monobloc, 14.2, 5.7, N), (ForgetMore, 13.32, 6., N), (Missing, 15.3, 6.55, E),
        (LostCat, 9.05, 7., E), (Monobloc, 8.24, 5.72, 172.), (Bag, 17.3, 3.5, 50.), (Stool, 16.9, 6.3, 0.),
        (Crate, 12.3, 5.85, 0.), (Crate, 12.3, 5.85, 8.), (Boombox, 12.3, 5.9, N), (Can, 19.6, 5.7, W),
        (Potplant, 8., 3.5, 0.), (Meter, 17.4, 7.5, N),
    ]);
    // The pawnbroker: a lifetime of other people's things.
    put(l, 0., &[
        (Register, 9.8, 0.9, E), (Stool, 8.75, 0.95, 0.), (Lamp, 9.75, -0.2, 60.), (RugRed, 12.6, 1.2, 90.),
        (Tallclock, 14.7, -0.9, S), (Bust, 13., -0.85, S), (Horse, 13.5, -0.85, 20.), (Cassette, 13.9, -0.85, 0.),
        (Television, 8.1, 0.1, E), (Photocamera, 8.1, 0.47, E), (Boombox, 8.05, 0.95, E), (Shark, 8.08, 1.68, 0.),
        (Vase, 9.5, 2.58, 0.), (Teaset, 10.2, 2.5, N), (Clock, 11.8, 2.75, N), (Suitcase, 14.7, 2.4, 10.), (SuitcaseB, 14.7, 2.1, 5.),
        (Wheelchair, 12.2, -0.55, 10.), (Portrait, 12.4, -1.1, S), (Moon, 8.4, 2.7, N), (SellMemory, 9.7, -1.1, S),
    ]);
    // The clinic.
    put(l, 0., &[
        (Barber, 13.3, -8.7, S), (Toolcart, 14., -6.2, 85.), (Drawers, 13.6, -10., S), (Meter, 14., -6.1, 100.),
        (Dining, 8.4, -6.2, W), (Dining, 7.6, -4.7, E), (Dining, 7.6, -5.4, E), (Laptop, 9.5, -6.2, W), (Register, 9.5, -5.2, W),
        (Potplant, 7.7, -7.6, 30.), (Consent, 10.6, -4.3, N), (WeKeep, 13.6, -4.3, N), (LiveTwice, 7.3, -7.9, E),
        (Medkit, 9.5, -7., 80.), (Crate, 12.3, -10., 0.), (Crate, 12.3, -10., 9.),
    ]);
    // Ladder Lane and the back passage.
    put(l, 0., &[
        (Bag, 8.1, -3.7, 0.), (Bag, 8.6, -3.62, 80.), (Can, 9.3, -3.7, S), (Crate, 13.6, -1.7, 5.), (Crate, 13.6, -1.7, 95.),
        (Jerrycan, 16., -1.6, 10.), (Tyre, 16.6, -1.75, 0.), (TagUp, 15.9, -1.5, N), (Employee, 12.5, -1.5, N),
        (Carton, 8.8, -12.3, 10.), (Bag, 9.5, -12.25, 40.), (Utility, 13.4, -12.4, S), (Crate, 17., -10.9, 90.), (Barrier, 7.6, -16.4, 80.),
        (Missing, 11.2, -10.7, N), (Remembers, 15.4, -12.5, S), (Extinguisher, 12.4, -10.8, N),
    ]);
    // At 4 m: the terrace, the gallery, the balcony.
    put(l, UP, &[
        (Monobloc, 9.2, 15.8, 30.), (Monobloc, 11.9, 15.9, -40.), (Crate, 10.6, 15.9, 0.), (Crate, 10.6, 15.9, 6.), (Thermos, 10.6, 15.9, 0.),
        (Propane, 12.9, 16.5, 0.), (Ladder, 7.4, 16.4, 90.), (Jerrycan, 7.1, 12., 0.),
        (Aircon, 8.2, 7.6, W), (Boots, 8.1, 6.4, W), (Potplant, 7.9, 2.75, 0.), (Suitcase, 8.05, 0.5, 90.),
        (Potplant, 7.95, -5.7, 0.), (Bag, 8., -7., 20.), (Aircon, 8.2, -10., W), (Monobloc, 7.95, -14.9, W), (Tyre, 7.95, -12.7, 0.),
        (Boots, 18.6, 6.4, E), (Monobloc, 18.75, -1., E), (Carton, 18.6, -9.8, 10.), (Aircon, 18.4, -8.6, E), (Potplant, 18.75, -4.4, 0.),
        (Potplant, 18.8, 5.3, 0.),
        // The terrace at the north end.
        (Table, 15.6, -14.6, 5.), (Monobloc, 14.7, -14.5, E), (Monobloc, 16.5, -14.3, -75.), (Boombox, 15.6, -15., 10.), (Food, 15.55, -14.3, 60.),
        (Stove, 16.9, -13.2, W), (Kettle, 16.9, -13.2, 30.), (Crate, 14.6, -12.8, 80.), (Crate, 14.6, -12.8, 89.), (Potplant, 13.95, -16.5, 0.),
        (Daybed, 14., -15., E), (Compressor, 15.3, -16.4, 90.), (Can, 13.9, -13.2, E), (Bag, 13.9, -12.4, 0.), (Floodlight, 13.9, -11.1, 130.),
    ]);
    // The cook's flat, his bed under the deck he keeps his life on.
    l.put(Kind::Bed, 16.5, UP + 0.015, 15.7, V(1., 0.4, 2.));
    put(l, UP, &[
        (Cooker, 14.3, 16.3, N), (Cabinet, 15.3, 16.4, N), (Microwave, 15.3, 16.5, N), (Sofa, 18.6, 16.2, N),
        (Sidetable, 17.35, 16.4, N), (Lamp, 17.35, 16.4, 120.), (LostCat, 14.4, 16.7, N), (Photo, 15.05, 16.45, 160.), (RugGrey, 17., 15.2, 0.),
        (Boots, 15.6, 15.6, 20.), (Television, 17.4, 14., 10.),
    ]);
    put(l, UP + 2.35, &[(Suitcase, 14.3, 16.2, 10.), (Books, 15.1, 15.9, 5.), (Pillows, 16.6, 16.2, 80.), (Horse, 15.1, 16.4, 150.), (Carton, 15.7, 16.4, 85.), (Candles, 16., 15.7, 0.)]);
    // The hotel and the hallway.
    put(l, UP, &[
        (Boots, 9.2, 1.2, S), (Boots, 12.9, 1.15, 10.), (SuitcaseB, 11.2, 1.2, 0.), (Mirror, 15.2, -0.2, W), (Carton, 15., 0.4, 90.),
        (Curfew, 11.6, 2.6, N), (Monobloc, 14.9, 1.3, W), (Clock, 10.2, 2.6, N),
        (Potplant, 9.3, 3.3, 0.), (Crate, 12.4, 3.2, 0.), (Crate, 12.4, 3.2, 10.), (Boots, 10.7, 4.7, N), (Boots, 13.9, 4.7, 170.),
        (TagWho, 16.6, 3., S), (Sidetable, 17.8, 3.2, S), (Vase, 17.8, 3.2, 0.), (Bag, 15.3, 4.6, 30.),
    ]);
    // The roofs.
    put(l, 2. * UP, &[
        (Monobloc, 7.35, 7.2, 60.), (Crate, 12.4, 6.6, 0.), (Crate, 12.4, 6.6, 9.), (Jerrycan, 12.9, 6.7, 40.), (Crate, 7.6, 4.6, 5.), (Crate, 7.6, 4.6, 15.),
        (Ladder, 17.6, 3.5, S), (Monobloc, 8.6, -7.6, 130.), (Carton, 11.4, -4.5, 10.), (Aircon, 18.4, 0.6, E), (Aircon, 18.4, -6., E),
        (Potplant, 14.2, 16.4, 0.), (Monobloc, 14.8, 14.2, 200.), (Searchlight, 19.4, -9.9, 90.),
    ]);
    put(l, 3. * UP, &[(Monobloc, 8., -0.6, -60.), (Bag, 13.2, 2.6, 20.), (Toolbox, 13.4, 0.2, 40.)]);
    // On the pawnbroker's shelves, five boards high. A list would drop all of it on top.
    let boards = [0.075, 0.565, 1.055, 1.545, 2.035];
    for (board, z, item, degrees) in [
        (0, -0.4, Television, -80.), (0, 0.4, Toolbox, -90.), (0, 1.1, Crt, -95.), (0, 1.9, Toolbox, -70.),
        (1, -0.5, Kettle, -120.), (1, 0.1, Megaphone, -60.), (1, 0.8, Books, -90.), (1, 1.5, Boots, -80.), (1, 2.1, Thermos, 0.),
        (2, -0.6, Horse, -100.), (2, 0., Vase, 0.), (2, 0.5, Cassette, -90.), (2, 1.1, Duck, -70.), (2, 1.8, Microwave, -88.),
        (3, -0.5, Teaset, -90.), (3, 0.4, Photocamera, -60.), (3, 0.8, Photo, -80.), (3, 1.3, Horse, -140.), (3, 2., Books, -90.),
        (4, -0.4, Suitcase, -90.), (4, 0.7, Bust, -90.),
    ] {
        l.things.push(Thing { item, p: V(15.27, boards[board], z), turn: f32::to_radians(degrees), fit: clutter::Fit::Stowed });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::run;

    /// Run along a line of points with the forward key held, and fail when that takes
    /// longer than it should.
    fn dash(from: V, way: &[V]) {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.cams.clear();
        g.b = body(from);
        g.b.ground = true;
        let mut keys = [0; 512];
        keys[26] = 1;
        let mut from = from;
        for &goal in way {
            let long = (goal - from).flat().len();
            let limit = (long / 4.5 * 120.) as usize + 150;
            let mut steps = 0;
            while (goal - g.b.p).flat().len() > 0.35 {
                let to = goal - g.b.p;
                g.yaw = to.0.atan2(-to.2);
                g.tick(1. / 120., &keys);
                steps += 1;
                assert!(steps < limit, "stuck at {:?} on the way from {from:?} to {goal:?}", g.b.p);
            }
            assert!((g.b.p.1 - goal.1).abs() < 0.6, "at {:?} instead of {goal:?}", g.b.p);
            from = goal;
        }
        assert_eq!(g.hp, 100.);
    }
    fn both_ways(way: &[V]) {
        dash(way[0], &way[1..]);
        let back: Vec<V> = way.iter().rev().copied().collect();
        dash(back[0], &back[1..]);
    }

    #[test]
    fn five_ways_lead_from_the_street_to_the_market() {
        // Fish Lane, through the kitchen, the arcade, Ladder Lane, and the back passage.
        both_ways(&[V(4., 0., 9.5), V(21.6, 0., 9.5)]);
        both_ways(&[V(5., 0., 13.), V(9., 0., 13.), V(12., 0., 15.), V(21.6, 0., 15.)]);
        both_ways(&[V(4., 0., 4.6), V(21.6, 0., 4.6)]);
        both_ways(&[V(4., 0., -2.7), V(21.6, 0., -2.7)]);
        both_ways(&[V(5., 0., -9.), V(6., 0., -11.6), V(21.6, 0., -11.6)]);
        // To the forecourt, and through the shops.
        both_ways(&[V(5., 0., -9.), V(6.8, 0., -12.), V(6.8, 0., -20.)]);
        both_ways(&[V(13., 0., 4.6), V(13., 0., 1.8), V(11., 0., 1.), V(11., 0., -2.7)]);
        both_ways(&[V(5., 0., -9.), V(9., 0., -9.), V(12., 0., -6.), V(12., 0., -2.7)]);
        both_ways(&[V(10., 0., 9.5), V(10., 0., 13.), V(12., 0., 15.)]);
    }

    #[test]
    fn the_gallery_is_a_loop_with_stairs_at_both_ends() {
        // Up at the start, along the street, down to the forecourt.
        both_ways(&[
            V(5.6, 0., 17.7), V(12.9, 4., 17.7), V(12.9, 4., 16.), V(9.1, 4., 13.), V(9., 4., 9.), V(7.4, 4., 7.), V(7.4, 4., -16.),
            V(7.4, 4., -17.7), V(15.4, 0., -17.7),
        ]);
        // Up from the yard, across the terrace, through the hallway and back along the market.
        both_ways(&[V(20.4, 0., 12.7), V(12.6, 4., 12.7), V(8.9, 4., 10.5), V(7.4, 4., 4.), V(19.1, 4., 4.), V(19.1, 4., -11.6), V(7.4, 4., -11.6)]);
        // From there to the roofs.
        both_ways(&[V(16., 4., -11.6), V(17., 4., -16.6), V(19.1, 4., -16.6), V(19.1, 8., -10.), V(19.1, 8., 4.), V(11.9, 8., 4.4), V(11.8, 8., 6.4)]);
        // Through the hotel.
        both_ways(&[V(7.4, 4., 1.7), V(13.9, 4., 1.7), V(13.9, 4., 4.)]);
    }

    #[test]
    fn guards_find_their_way_everywhere() {
        let n = &level().nav;
        let street = V(5., 0., 8.);
        for goal in [
            V(10., 0., 14.), V(17., 0., 15.), V(13., 0., 4.6), V(10., 0., 1.), V(10., 0., -7.), V(14., 0., -11.6), V(7., 0., -15.),
            V(10., UP, 14.), V(7.4, UP, 5.), V(7.4, UP, -8.), V(12., UP, 1.8), V(13., UP, 4.), V(19., UP, 0.), V(17., UP, 14.8),
            V(16., UP, -14.), V(19., 8., -2.), V(12., 8., 6.),
        ] {
            let path = n.path(street, goal).unwrap_or_else(|| panic!("no way to {goal:?}"));
            let end = path.last().copied().unwrap_or(street);
            assert!((end - goal).len() < 1.6, "{goal:?} ends at {end:?}");
        }
    }

    #[test]
    fn every_roof_is_within_reach_of_the_next() {
        let mut g = Game::new();
        g.menu = false;
        for (from, look, y) in [
            (START, V(7., 3.9, 17.), 4.),
            (V(10., 4., 12.), V(12., 7.9, 8.), 8.),
            (V(12., 8., 5.), V(12., 11.9, 3.2), 12.),
            (V(13., 12., -0.6), V(14., 15.9, -4.), 16.),
            (V(13.5, 16., -9.), V(12., 19.9, -10.6), 20.),
        ] {
            g.b = body(from);
            g.b.ground = true;
            let v = (look - g.eye()).unit();
            (g.yaw, g.pitch) = (v.0.atan2(-v.2), v.1.asin());
            let p = g.target().unwrap_or_else(|| panic!("no landing at {look:?}"));
            assert!((p.1 - y).abs() < 0.01 && (p - from).len() <= 11., "from {from:?} to {p:?}");
        }
        run(&mut g, 0.1);
    }

    /// Something firm in this column of air?
    fn covered(p: V, (from, to): (f32, f32)) -> bool {
        level().w.iter().any(|b| {
            let (low, high) = (b.p - b.h, b.p + b.h);
            !matches!(b.kind, Kind::Glass | Kind::Rail | Kind::Prop | Kind::Body)
                && p.0 > low.0 && p.0 < high.0 && p.2 > low.2 && p.2 < high.2 && high.1 >= from && low.1 <= to
        })
    }

    #[test]
    fn rooms_are_dry_and_the_ground_is_closed() {
        for r in &ROOMS {
            let [a, b, c, d] = r.area;
            for i in 0..=20 {
                for k in 0..=20 {
                    let p = V(a + (b - a) * (i as f32 + 0.5) / 21., 0., c + (d - c) * (k as f32 + 0.5) / 21.);
                    assert!(covered(p, (r.y.1 - 0.05, r.y.1 + 0.4)), "no ceiling over {} at {p:?}", r.name);
                    assert!(covered(p, (r.y.0 - 0.4, r.y.0 + 0.05)), "no floor in {} at {p:?}", r.name);
                }
            }
        }
        for x in 0..32 {
            for z in 0..74 {
                let p = V(5.3 + 0.5 * x as f32, 0., -18.4 + 0.5 * z as f32);
                assert!(covered(p, (-0.6, 0.02)), "a hole in the street at {p:?}");
            }
        }
    }

    #[test]
    fn every_larger_room_has_a_place_to_hide_above_everybody() {
        let mut g = Game::new();
        g.menu = false;
        for (from, look, y) in [
            (V(9.4, 0.02, 13.), V(12.2, 2.41, 12.3), 2.4),
            (V(18.4, UP + 0.02, 14.4), V(15.6, UP + 2.36, 15.8), UP + 2.35),
            (V(12.6, UP + 0.02, 1.9), V(12.6, UP + 2.4, 0.4), UP + 2.4),
        ] {
            g.b = body(from);
            g.b.ground = true;
            let v = (look - g.eye()).unit();
            (g.yaw, g.pitch) = (v.0.atan2(-v.2), v.1.asin());
            let p = g.target().unwrap_or_else(|| panic!("no landing at {look:?}"));
            assert!((p.1 - y).abs() < 0.08, "from {from:?} to {p:?}");
        }
    }

    #[test]
    fn everything_worth_taking_can_be_reached() {
        let l = level();
        let spots: Vec<V> = l.nav.nodes.iter().copied().filter(|n| inside(*n)).collect();
        for i in l.loot.iter().filter(|i| inside(i.p)) {
            let near = spots.iter().any(|n| (i.p - *n).len() < world::REACH || (i.p - *n - Y * 1.6).len() < world::REACH);
            assert!(near, "{:?} at {:?} is out of reach", i.item, i.p);
        }
    }

    #[test]
    fn the_patrol_really_walks_its_round() {
        let mut g = Game::new();
        g.menu = false;
        g.b.p = V(0., 60., 60.);
        g.b.ground = true;
        let long = |v: &Guard| level().cast[v.spawn].route.len() == 8 && inside(v.home);
        let i = g.guards.iter().position(long).unwrap();
        g.guards.swap(1, i);
        g.guards.truncate(2);
        let route = &level().cast[g.guards[1].spawn].route;
        let mut met = vec![false; route.len()];
        for _ in 0..240 * 60 {
            g.b.p = V(0., 60., 60.);
            g.b.v = O;
            g.tick(1. / 60., &[0; 512]);
            for (k, q) in route.iter().enumerate() {
                met[k] |= (g.guards[1].b.p - q.p).len() < 1.;
            }
        }
        assert!(met.iter().all(|m| *m), "{met:?}, now at {:?}", g.guards[1].b.p);
        assert_eq!(g.guards[1].mind, Mind::Routine);
    }

    #[test]
    fn small_things_are_drawn_whenever_they_can_be_seen() {
        // From every place somebody can stand, look at everything that lies around here.
        let l = level();
        let walls: Vec<Block> = l.w.iter().filter(|b| !b.kind.clear() && inside(b.p)).copied().collect();
        let things: Vec<(V, f32)> = l.things.iter().map(|t| t.bounds()).filter(|b| inside(b.p)).map(|b| (b.p, b.h.len())).collect();
        let (mut hidden, mut missed) = (0, 0);
        for n in l.nav.nodes.iter().filter(|n| n.0 > -6. && n.0 < 24. && n.2.abs() < 24. && n.1 > -0.5).step_by(2) {
            // The answer is a step old, and still nobody may miss anything.
            let eye = *n + Y * 1.6;
            let before = eye + V(0.24, 0., -0.24);
            for (p, r) in things.iter().filter(|(p, _)| (*p - eye).len() > 6. && (*p - eye).len() < 40.) {
                if hides(before, *p, *r) {
                    hidden += 1;
                    missed += clear(&walls, eye, *p) as i32;
                }
            }
        }
        assert!(hidden > 1000 && missed * 1000 < hidden, "{missed} of {hidden} would turn up late");
    }

    #[test]
    fn nobody_gets_stuck_in_a_sleeper() {
        for (i, (low, high)) in CAPSULES.iter().enumerate().filter(|(i, _)| !CAPSULE_SHUT.contains(i)) {
            for z in [-0.75, 0., 0.5] {
                let mut g = Game::new();
                g.menu = false;
                g.guards.truncate(1);
                g.b = body(V((low.0 + high.0) * 0.5, low.1 + 0.02, z));
                (g.crouch, g.low) = (true, 1.);
                g.yaw = std::f32::consts::PI;
                let mut keys = [0; 512];
                keys[26] = 1;
                run_keys(&mut g, &keys, 2.);
                assert!(g.b.p.2 > 1., "still in number {}: {:?}", i + 1, g.b.p);
            }
        }
    }
    fn run_keys(g: &mut Game, keys: &[u8; 512], time: f32) {
        for _ in 0..(time * 120.) as i32 {
            g.tick(1. / 120., keys);
        }
    }
}
