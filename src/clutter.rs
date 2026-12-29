//! What people leave lying around: bins, boxes, tools, coffee, paperwork.
//!
//! This file knows what exists and where it stands. The big things are solid, so
//! they also work as cover. The small ones are only there to be looked at. The
//! models are drawn by litter.rs.
//!
//! Every entry in the lists below is `(item, x, z, direction)`. Heights are found
//! by letting the thing drop onto whatever is below it, and furniture slides back
//! until it touches the wall behind it. So the lists stay short, and nothing
//! floats when a desk moves. The tests at the bottom check that nothing overlaps.
//!
//! Three kinds of things are added without a list: goods on every shelf, plants
//! in every planter, and real chairs, desks and beds in place of the plain boxes
//! that level.rs uses for them.
use super::*;

/// Which way something faces, in degrees around the vertical axis.
const S: f32 = 0.;
const E: f32 = 90.;
const N: f32 = 180.;
const W: f32 = -90.;

/// How something is put into the world.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Rest {
    /// Dropped onto the floor, a desk or the pile below.
    Loose,
    /// Also slides back against the wall behind it.
    Backed,
    /// Hangs on the wall behind it, this far above the floor.
    Hung(f32),
    /// Spread out on the floor. Furniture stands on top of it.
    Flat,
}

macro_rules! items {
    ($($name:ident $file:literal [$x:literal $y:literal $z:literal] $rest:expr, $solid:literal;)*) => {
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        pub enum Piece { $($name),* }
        impl Piece {
            pub const ALL: &'static [Piece] = &[$(Piece::$name),*];
            /// Name inside packed/clutter.ncl.
            pub fn name(self) -> &'static str {
                match self { $(Piece::$name => $file),* }
            }
            /// Width, height and depth in metres when it faces south.
            pub fn size(self) -> V {
                match self { $(Piece::$name => V($x, $y, $z)),* }
            }
            pub fn rest(self) -> Rest {
                match self { $(Piece::$name => $rest),* }
            }
            /// Does it stop people, bullets and eyes?
            pub fn solid(self) -> bool {
                match self { $(Piece::$name => $solid),* }
            }
        }
    };
}
items! {
    Can "can" [0.65 0.91 0.55] Rest::Loose, true;
    Bag "bag" [0.53 0.58 0.47] Rest::Loose, false;
    Carton "box" [0.39 0.35 0.52] Rest::Loose, false;
    Tyre "tyre" [0.61 0.61 0.17] Rest::Loose, false;
    Aircon "aircon" [0.80 0.93 0.38] Rest::Hung(2.7), false;
    Barrier "barrier" [1.55 0.83 0.64] Rest::Loose, true;
    Utility "utility" [0.53 1.13 0.44] Rest::Backed, true;
    Cabinet "cabinet" [0.93 1.13 0.44] Rest::Backed, true;
    Crate "crate" [0.51 0.26 0.41] Rest::Loose, false;
    Chest "chest" [1.25 0.47 0.53] Rest::Loose, true;
    Shelves "shelves" [1.11 2.15 0.51] Rest::Backed, true;
    Rack "rack" [0.92 1.91 0.61] Rest::Backed, true;
    Toolcart "toolcart" [1.28 0.97 0.76] Rest::Loose, true;
    Handtruck "handtruck" [0.60 1.41 0.70] Rest::Loose, false;
    Propane "propane" [0.34 0.56 0.34] Rest::Loose, false;
    Cement "cement" [0.47 0.19 0.71] Rest::Loose, false;
    Tub "tub" [0.46 0.42 0.64] Rest::Loose, false;
    Toolbox "toolbox" [0.41 0.31 0.28] Rest::Loose, false;
    Jerrycan "jerrycan" [0.37 0.51 0.18] Rest::Loose, false;
    Spray "spray" [0.20 0.22 0.08] Rest::Loose, false;
    Powerbox "powerbox" [0.47 0.51 0.40] Rest::Hung(1.5), false;
    Laptop "laptop" [0.66 0.55 0.49] Rest::Loose, false;
    Clipboard "clipboard" [0.23 0.05 0.34] Rest::Loose, false;
    Binder "binder" [0.18 0.03 0.21] Rest::Loose, false;
    Notebook "notebook" [0.37 0.02 0.21] Rest::Loose, false;
    Papers "papers" [0.52 0.02 0.65] Rest::Loose, false;
    Lamp "lamp" [0.21 0.90 0.62] Rest::Loose, false;
    Thermos "thermos" [0.15 0.31 0.11] Rest::Loose, false;
    Kettle "kettle" [0.33 0.31 0.25] Rest::Loose, false;
    Clock "clock" [0.33 0.33 0.04] Rest::Hung(2.4), false;
    Screen "screen" [1.10 1.80 0.92] Rest::Loose, true;
    Drawers "drawers" [1.15 1.88 0.49] Rest::Backed, true;
    Coffee "coffee" [2.17 1.72 1.08] Rest::Loose, true;
    Wetfloor "wetfloor" [0.30 0.64 0.36] Rest::Loose, false;
    Extinguisher "extinguisher" [0.28 0.67 0.37] Rest::Backed, false;
    Firealarm "firealarm" [0.11 0.15 0.03] Rest::Hung(1.5), false;
    Microscope "microscope" [0.22 0.47 0.50] Rest::Loose, false;
    Medkit "medkit" [0.53 0.10 0.36] Rest::Loose, false;
    Wheelchair "wheelchair" [0.83 1.11 1.10] Rest::Loose, false;
    Meter "meter" [0.22 0.28 0.21] Rest::Loose, false;
    Circuit "circuit" [0.41 0.08 0.40] Rest::Loose, false;
    Sofa "sofa" [1.81 0.71 0.82] Rest::Backed, true;
    Armchair "armchair" [0.83 1.03 0.99] Rest::Loose, true;
    Table "table" [0.61 0.40 1.21] Rest::Loose, true;
    Ottoman "ottoman" [0.89 0.63 0.63] Rest::Loose, true;
    Bust "bust" [0.28 0.52 0.31] Rest::Loose, false;
    Vase "vase" [0.21 0.41 0.21] Rest::Loose, false;
    Urn "urn" [0.22 0.54 0.22] Rest::Loose, false;
    Portrait "portrait" [0.60 0.85 0.02] Rest::Hung(1.75), false;
    Landscape "landscape" [0.76 0.51 0.04] Rest::Hung(1.75), false;
    Picture "picture" [0.39 0.51 0.03] Rest::Hung(1.75), false;
    Chair "chair" [0.57 1.02 0.69] Rest::Loose, false;
    Stool "stool" [0.33 0.82 0.33] Rest::Loose, false;
    Barstool "barstool" [0.47 1.02 0.48] Rest::Loose, false;
    Dining "dining" [0.44 0.97 0.59] Rest::Loose, false;
    Lounge "lounge" [1.01 1.18 1.20] Rest::Loose, true;
    Barber "barber" [0.77 1.50 1.34] Rest::Loose, true;
    Monobloc "monobloc" [0.65 0.89 0.64] Rest::Loose, false;
    Bedframe "bedframe" [0.90 1.21 2.00] Rest::Loose, false;
    Bureau "desk" [1.90 0.76 0.91] Rest::Loose, false;
    Crt "crt" [0.41 0.42 0.36] Rest::Loose, false;
    Television "television" [0.61 0.47 0.47] Rest::Loose, false;
    Camera "camera" [0.22 0.31 0.60] Rest::Hung(3.2), false;
    Cart "cart" [1.29 1.11 0.89] Rest::Loose, true;
    Drill "drill" [0.28 1.06 0.52] Rest::Loose, false;
    Hydrant "hydrant" [0.28 0.81 0.32] Rest::Loose, false;
    TreeA "tree_a" [1.21 2.19 1.15] Rest::Loose, false;
    TreeB "tree_b" [1.42 1.68 1.35] Rest::Loose, false;
    FernA "fern_a" [1.00 0.44 0.90] Rest::Loose, false;
    FernB "fern_b" [0.88 0.36 0.78] Rest::Loose, false;
    Broadleaf "broadleaf" [0.67 0.47 0.59] Rest::Loose, false;
    Anthurium "anthurium" [0.84 0.52 0.63] Rest::Loose, false;
    Potplant "potplant" [0.70 0.85 0.67] Rest::Loose, false;
    Statue "statue" [1.47 1.74 1.56] Rest::Loose, true;
    Tallclock "tallclock" [0.63 2.19 0.43] Rest::Backed, true;
    Mirror "mirror" [0.78 1.19 0.04] Rest::Hung(1.78), false;
    Chess "chess" [0.55 0.11 0.55] Rest::Loose, false;
    Horse "horse" [0.21 0.42 0.33] Rest::Loose, false;
    Shark "shark" [0.35 0.43 0.76] Rest::Loose, false;
    Commode "commode" [1.20 1.21 0.58] Rest::Backed, true;
    Candles "candles" [0.10 0.35 0.10] Rest::Loose, false;
    Photo "photo" [0.10 0.25 0.20] Rest::Loose, false;
    Pillows "pillows" [0.94 0.45 0.45] Rest::Loose, false;
    Sidetable "sidetable" [0.55 0.55 0.45] Rest::Loose, false;
    Suitcase "suitcase" [0.69 0.57 0.24] Rest::Loose, false;
    SuitcaseB "suitcase_b" [0.69 0.57 0.24] Rest::Loose, false;
    Bookshelf "bookshelf" [1.37 2.06 0.58] Rest::Backed, true;
    Gasmask "gasmask" [0.21 1.13 0.31] Rest::Loose, false;
    Boots "boots" [0.29 0.37 0.27] Rest::Loose, false;
    Alarm "alarm" [0.13 0.17 0.06] Rest::Loose, false;
    Cat "cat" [0.15 0.28 0.25] Rest::Loose, false;
    Duck "duck" [0.21 0.29 0.30] Rest::Loose, false;
    Mousetrap "mousetrap" [0.05 0.02 0.10] Rest::Loose, false;
    Rat "rat" [0.07 0.07 0.33] Rest::Loose, false;
    Grandbed "bed" [2.27 1.12 2.57] Rest::Loose, false;
    Blanket "blanket" [1.07 0.48 1.81] Rest::Loose, false;
    Curtain "curtain" [0.91 3.63 0.23] Rest::Hung(1.84), false;
    RugRed "rug_red" [3.30 0.05 2.20] Rest::Flat, false;
    RugLong "rug_long" [1.00 0.01 4.40] Rest::Flat, false;
    RugGrey "rug_grey" [3.80 0.03 2.80] Rest::Flat, false;
    Doormat "mat" [3.00 0.01 1.90] Rest::Flat, false;
    // Outdoors, and in poorer homes.
    Car "car" [1.79 1.41 4.38] Rest::Loose, true;
    Payphone "payphone" [0.40 0.74 0.30] Rest::Hung(1.45), false;
    Stove "stove" [0.59 0.86 0.59] Rest::Loose, true;
    Picnic "picnic" [1.93 0.64 2.60] Rest::Loose, true;
    Daybed "daybed" [1.97 1.13 0.85] Rest::Backed, true;
    Floodlight "floodlight" [0.77 1.73 0.76] Rest::Loose, false;
    Cooker "cooker" [0.50 0.86 0.65] Rest::Backed, true;
    Microwave "microwave" [0.59 0.29 0.41] Rest::Loose, false;
    Toolchest "toolchest" [0.69 0.65 0.41] Rest::Loose, true;
    Compressor "compressor" [0.51 1.00 1.42] Rest::Loose, true;
    Boombox "boombox" [0.72 0.47 0.19] Rest::Loose, false;
    Register "register" [0.48 0.50 0.50] Rest::Loose, false;
    Teaset "teaset" [0.83 0.15 0.43] Rest::Loose, false;
    Food "food" [0.52 0.24 0.11] Rest::Loose, false;
    Books "encyclopedia" [0.55 0.24 0.16] Rest::Loose, false;
    Photocamera "photocamera" [0.15 0.08 0.09] Rest::Loose, false;
    Cassette "cassette" [0.13 0.24 0.05] Rest::Loose, false;
    Megaphone "megaphone" [0.37 0.30 0.23] Rest::Loose, false;
    Searchlight "searchlight" [0.17 0.18 0.25] Rest::Loose, false;
    Manhole "manhole" [0.69 0.07 0.69] Rest::Flat, false;
    Ladder "ladder" [0.96 1.33 0.50] Rest::Loose, false;
    Dartboard "dartboard" [0.45 0.45 0.04] Rest::Hung(1.73), false;
    Folding "folding" [1.42 1.76 0.41] Rest::Loose, true;
    Island "p_island" [1.99 1.30 0.06] Rest::Hung(1.95), false;
    Socrates "p_socrates" [2.10 1.48 0.06] Rest::Hung(1.95), false;
    Fortune "p_fortune" [1.46 1.24 0.06] Rest::Hung(1.9), false;
    Wheat "p_wheat" [1.52 1.23 0.06] Rest::Hung(1.9), false;
    Moon "p_moon" [0.98 0.82 0.05] Rest::Hung(1.85), false;
    Quill "p_quill" [0.78 0.58 0.04] Rest::Hung(1.75), false;
    Strandgade "p_strandgade" [0.94 0.78 0.05] Rest::Hung(1.75), false;
    Rembrandt "p_rembrandt" [0.85 0.98 0.05] Rest::Hung(1.8), false;
    Toledo "p_toledo" [1.30 1.42 0.06] Rest::Hung(1.9), false;
    Vanitas "p_vanitas" [0.73 1.01 0.05] Rest::Hung(1.8), false;
    Pareja "p_pareja" [0.88 0.99 0.05] Rest::Hung(1.8), false;
    SellMemory "sell_memory" [0.62 0.93 0.01] Rest::Hung(1.65), false;
    ForgetMore "forget_more" [0.62 0.93 0.01] Rest::Hung(1.65), false;
    Remembers "voss_remembers" [0.62 0.93 0.01] Rest::Hung(1.65), false;
    Missing "missing" [0.62 0.93 0.01] Rest::Hung(1.6), false;
    Curfew "curfew" [0.62 0.93 0.01] Rest::Hung(1.7), false;
    LiveTwice "live_twice" [0.62 0.93 0.01] Rest::Hung(1.65), false;
    Recall "recall" [0.62 0.93 0.01] Rest::Hung(1.65), false;
    Employee "employee" [0.62 0.93 0.01] Rest::Hung(1.7), false;
    Danger "danger" [0.62 0.93 0.01] Rest::Hung(1.7), false;
    Consent "consent" [0.62 0.93 0.01] Rest::Hung(1.65), false;
    WeKeep "we_keep" [0.62 0.93 0.01] Rest::Hung(1.65), false;
    LostCat "lost_cat" [0.62 0.93 0.01] Rest::Hung(1.55), false;
    TagRemember "g_remember" [2.70 1.80 0.01] Rest::Hung(1.7), false;
    TagNull "g_null" [2.70 1.80 0.01] Rest::Hung(1.6), false;
    TagWho "g_who" [2.70 1.80 0.01] Rest::Hung(1.6), false;
    TagEye "g_eye" [2.70 1.80 0.01] Rest::Hung(1.7), false;
    TagKept "g_kept" [2.70 1.80 0.01] Rest::Hung(1.6), false;
    TagUp "g_look_up" [2.70 1.80 0.01] Rest::Hung(1.6), false;
}
use Piece::*;

/// How far a rug lifts what stands on it.
const PILE: f32 = 0.013;

impl Piece {
    /// Sprayed onto the wall, so the wall shows through.
    pub fn paint(self) -> bool {
        matches!(self, TagRemember | TagNull | TagWho | TagEye | TagKept | TagUp)
    }
}

impl Piece {
    /// Hangs in a gilded frame, with a small lamp above it.
    pub fn framed(self) -> bool {
        matches!(
            self,
            Island | Socrates | Fortune | Wheat | Moon | Quill | Strandgade | Rembrandt | Toledo | Vanitas | Pareja
        )
    }
}

/// Where a thing came from.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Fit {
    /// From one of the lists.
    Free,
    /// Stored on a shelf of the last thing that is not.
    Stowed,
    /// Drawn in place of one of the level's boxes.
    Instead,
    /// Growing in a planter.
    Planted,
}

/// One thing in its place.
#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub item: Piece,
    /// Middle of the underside, or of the back for things on walls.
    pub p: V,
    /// Turn around the vertical axis in radians. 0 faces south.
    pub turn: f32,
    pub fit: Fit,
}
impl Thing {
    /// The box around it, whichever way it is turned.
    pub fn bounds(&self) -> Block {
        let (s, c) = self.turn.sin_cos();
        let size = self.item.size();
        let h = V(
            (c * size.0).abs() + (s * size.2).abs(),
            size.1,
            (s * size.0).abs() + (c * size.2).abs(),
        ) * 0.5;
        let middle = match self.item.rest() {
            // The origin is on the wall, so the body lies in front of it.
            Rest::Hung(_) => V(s, 0., c) * (size.2 * 0.5),
            _ => Y * h.1,
        };
        Block { p: self.p + middle, h, kind: Kind::Prop }
    }
}

/// Can this carry something, or have something leaning on it?
fn firm(b: &Block) -> bool {
    !matches!(b.kind, Kind::Body | Kind::Glass | Kind::Rail | Kind::Door | Kind::Vent | Kind::Lift)
}

/// Where a thing touches the ground: in the middle and near its corners.
fn feet(item: Piece, turn: f32) -> [V; 5] {
    let (s, c) = turn.sin_cos();
    let half = item.size() * 0.33;
    [(0., 0.), (1., 1.), (-1., 1.), (1., -1.), (-1., -1.)]
        .map(|(i, k)| V(c * half.0 * i + s * half.2 * k, 0., c * half.2 * k - s * half.0 * i))
}

/// Put a list of things onto the storey whose floor is at height `y`.
pub fn put(l: &mut Level, y: f32, list: &[(Piece, f32, f32, f32)]) {
    // Rugs first, then furniture, then what stands on it.
    let mut list = list.to_vec();
    list.sort_by_key(|t| if t.0.rest() == Rest::Flat { 0 } else { 2 - t.0.solid() as u8 });
    for (item, x, z, degrees) in list {
        let above = match item.rest() {
            Rest::Hung(h) => h,
            _ => 0.,
        };
        place(l, item, V(x, y + above, z), degrees, 1.6);
    }
}

/// Put one thing onto a board of a shelf. Unlike in the lists above, what lies on
/// the next board, a metre higher, does not count.
pub fn shelve(l: &mut Level, item: Piece, at: V, degrees: f32) {
    place(l, item, at, degrees, 1.);
}

/// Put a thing at a point, or onto the highest thing there that is less than
/// `reach` above it.
fn place(l: &mut Level, item: Piece, at: V, degrees: f32, reach: f32) {
    let turn = degrees.to_radians();
    let size = item.size();
    let mut p = at;
    // Slide back to the wall.
    if matches!(item.rest(), Rest::Backed | Rest::Hung(_)) {
        let back = V(turn.sin(), 0., turn.cos()) * -1.;
        let from = at + if item.rest() == Rest::Backed { Y * (size.1 * 0.8) } else { O };
        let gap = l.w.iter().filter(|b| firm(b)).map(|b| b.ray(from, back)).fold(999., f32::min);
        if gap < 1.6 {
            let depth = if item.rest() == Rest::Backed { size.2 * 0.5 + 0.015 } else { 0.004 };
            p = p + back * (gap - depth);
        }
    }
    // Drop onto whatever is highest there: floor, desk, or something in the pile.
    if item.rest() == Rest::Flat {
        // Under the tables, not on them.
        let floors = l.w.iter().filter(|b| firm(b) && b.top() < at.1 + 0.05 && (p - b.p).0.abs() <= b.h.0 && (p - b.p).2.abs() <= b.h.2);
        p.1 = floors.map(|b| b.top()).fold(-99., f32::max);
        assert!(p.1 > at.1 - 0.1, "{item:?} has no floor at {at:?}");
    } else if !matches!(item.rest(), Rest::Hung(_)) {
        let feet = feet(item, turn);
        let under = |b: &Block| {
            let on = |q: V| {
                let d = p + q - b.p;
                d.0.abs() <= b.h.0 && d.2.abs() <= b.h.2
            };
            b.top() < at.1 + reach && feet.into_iter().any(on)
        };
        let blocks = l.w.iter().filter(|b| firm(b) && under(b)).map(|b| b.top());
        let things = l.things.iter().map(|t| (t, t.bounds())).filter(|(_, b)| under(b)).map(|(t, b)| {
            // Curled corners count for the picture, not for the furniture.
            if t.item.rest() == Rest::Flat { t.p.1 + PILE } else { b.top() }
        });
        p.1 = blocks.chain(things).fold(-99., f32::max);
        // These lists never change while playing, so the tests would notice.
        assert!(p.1 > at.1 - 0.9, "{item:?} fell from {at:?} to {}", p.1);
    }
    let thing = Thing { item, p, turn, fit: Fit::Free };
    if item.solid() {
        let mut b = thing.bounds();
        // A little slimmer than it looks, so that nobody catches on a handle.
        b.h = V(b.h.0 * 0.94, b.h.1, b.h.2 * 0.94);
        l.w.push(b);
    }
    l.things.push(thing);
    stock(l, thing);
}

/// Fill the boards of a shelf with goods. Always the same ones, picked by where
/// the shelf stands.
fn stock(l: &mut Level, shelf: Thing) {
    // Height of each board, and the room above it.
    let boards: &[(f32, f32)] = match shelf.item {
        Shelves => &[(0.135, 0.46), (0.645, 0.46), (1.155, 0.45), (1.655, 0.45)],
        Rack => &[(0.435, 0.44), (0.925, 0.44), (1.415, 0.44)],
        Drawers => &[(1.135, 0.29), (1.455, 0.28)],
        Toolcart => &[(0.205, 0.5)],
        Cart => &[(0.625, 0.36)],
        _ => return,
    };
    let goods: &[Piece] = match shelf.item {
        Drawers => &[Binder, Notebook, Medkit, Spray, Clipboard, Circuit, Binder],
        _ => &[Carton, Crate, Toolbox, Jerrycan, Medkit, Thermos, Meter, Binder, Carton, Spray, Kettle, Circuit],
    };
    let size = shelf.item.size();
    let mut seed = (shelf.p.0 * 31. + shelf.p.2 * 57. + shelf.p.1 * 11.).abs() as u32 * 97;
    let mut roll = || {
        seed += 1;
        chance(seed)
    };
    let (s, c) = shelf.turn.sin_cos();
    for &(height, room) in boards {
        let mut x = size.0 * -0.5 + 0.07 + 0.2 * roll();
        for _ in 0..7 {
            let item = goods[(roll() * goods.len() as f32) as usize % goods.len()];
            // Long things go in sideways.
            let across = item.size().2 > size.2 - 0.02 || (item.size().0 < size.2 - 0.02 && roll() < 0.3);
            let (wide, deep) = if across { (item.size().2, item.size().0) } else { (item.size().0, item.size().2) };
            if item.size().1 > room || deep > size.2 || x + wide > size.0 * 0.5 - 0.06 {
                continue;
            }
            let z = (size.2 - deep) * 0.4 * (roll() - 0.5);
            let at = x + wide * 0.5;
            let p = shelf.p + V(c * at + s * z, height, c * z - s * at);
            let turn = shelf.turn + if across { 1.571 } else { 0. } + 0.12 * (roll() - 0.5);
            l.things.push(Thing { item, p, turn, fit: Fit::Stowed });
            x += wide + 0.02 + 0.3 * roll() * roll();
        }
    }
}

/// Real furniture in place of the plain boxes of the level.
fn upholster(l: &mut Level) {
    let mut found = Vec::new();
    for b in &l.w {
        let size = b.h * 2.;
        let item = match b.kind {
            Kind::Seat if size.0.max(size.2) > 1.9 => continue, // garden benches
            Kind::Seat if size.0.max(size.2) > 1.7 && size.1 > 0.6 => Sofa,
            Kind::Seat if size.0.max(size.2) > 1. => continue,
            Kind::Seat if size.1 > 0.6 => Barstool,
            Kind::Seat if b.p.1 > 19. => Dining,
            Kind::Seat => Chair,
            Kind::Desk if b.p.1 > 4. && b.p.1 < 6. && (size - V(2., 0.75, 0.9)).len() < 0.05 => Bureau,
            Kind::Bed if size.0 > 2. => Grandbed,
            Kind::Bed if (size.2 - 2.).abs() < 0.01 && size.1 < 0.46 => Bedframe,
            _ => continue,
        };
        // Seats look at the closest table. Desks look at the closest seat.
        let other = if b.kind == Kind::Desk { Kind::Seat } else { Kind::Desk };
        let to = l
            .w
            .iter()
            .filter(|o| o.kind == other && (o.p.1 - b.p.1).abs() < 1.)
            .map(|o| {
                let d = b.p - o.p;
                (o.p + V(d.0.clamp(-o.h.0, o.h.0), 0., d.2.clamp(-o.h.2, o.h.2)) - b.p).flat()
            })
            .min_by(|a, b| a.len().total_cmp(&b.len()))
            .filter(|d| d.len() < 2.4);
        let turn = match (item, to) {
            (Bedframe | Grandbed, _) => 0.,
            // The sofas in the lobby and the penthouse look at the middle of the room.
            (Sofa, _) if size.0 < size.2 => -b.p.0.signum() * 1.5708,
            (Sofa, _) if b.p.1 < 5. => if b.p.2 < -42. { 0. } else { 3.1416 },
            (Sofa, _) => 0.,
            (_, Some(d)) if d.0.abs() > d.2.abs() => d.0.signum() * 1.5708,
            (_, Some(d)) => if d.2 > 0. { 0. } else { 3.1416 },
            _ => 0.,
        };
        // Nobody pushes their chair back in quite the same way.
        let loose = matches!(item, Chair | Dining | Barstool) as u8 as f32;
        let n = (b.p.0 * 13. + b.p.2 * 29.).abs() as u32;
        let turn = turn + loose * 0.7 * (chance(n) - 0.5);
        found.push(Thing { item, p: b.p - Y * b.h.1, turn, fit: Fit::Instead });
    }
    // Whoever sleeps in one of the narrow beds has been given a blanket.
    for b in l.w.iter().filter(|b| b.kind == Kind::Bed && (b.h.2 - 1.).abs() < 0.01 && b.h.0 < 0.6) {
        found.push(Thing { item: Blanket, p: b.p - Y * b.h.1, turn: 0., fit: Fit::Instead });
    }
    l.things.extend(found);
}

/// Trees and undergrowth for every planter.
fn garden_beds(l: &mut Level) {
    let beds: Vec<Block> = l.w.iter().copied().filter(|b| b.kind == Kind::Planter).collect();
    for b in beds {
        let mut seed = (b.p.0 * 71. + b.p.2 * 23. + b.p.1 * 3.).abs() as u32 * 131;
        let mut roll = || {
            seed += 1;
            chance(seed)
        };
        let soil = b.top() - 0.08;
        let along = if b.h.0 > b.h.2 { X } else { Z };
        let side = V(1., 0., 1.) - along;
        let (long, wide) = (b.h.dot(along) * 2., b.h.dot(side) * 2.);
        let mut plant = |item, u: f32, v: f32, turn| {
            let p = V(b.p.0, soil, b.p.2) + along * u + side * v;
            l.things.push(Thing { item, p, turn, fit: Fit::Planted });
        };
        // Trees only where the ceiling is high and the bed is wide.
        if wide > 1.4 {
            for i in 0..3 {
                let u = (i as f32 - 1.) * long * 0.31 + 0.3 * (roll() - 0.5);
                plant(if roll() < 0.6 { TreeA } else { TreeB }, u, 0.3 * (roll() - 0.5), roll() * 6.28);
            }
        }
        let count = (long * wide * 1.35).round().max(2.) as i32;
        for i in 0..count {
            let item = [FernA, FernB, Broadleaf, Anthurium, FernB, Anthurium][(roll() * 5.99) as usize];
            // Spread along the bed, in two loose rows.
            let u = ((i as f32 + 0.5 + 0.5 * (roll() - 0.5)) / count as f32 - 0.5) * (long - 0.5);
            let row = if i % 2 == 0 { 1. } else { -1. };
            plant(item, u, row * (wide * 0.5 - 0.34).max(0.) * (0.5 + 0.5 * roll()), roll() * 6.28);
        }
    }
}

/// Is this box of the level drawn as a real piece of furniture?
pub fn replaced(l: &Level, b: &Block) -> bool {
    matches!(b.kind, Kind::Seat | Kind::Desk | Kind::Bed)
        && l.things.iter().any(|t| t.fit == Fit::Instead && t.item != Blanket && (t.p + Y * b.h.1 - b.p).len() < 0.01)
}

/// Fill the whole level. Called once the walls and the furniture stand.
pub fn furnish(l: &mut Level) {
    streets(l);
    undercity(l);
    for y in &FLOOR[..5] {
        corridor(l, *y);
    }
    lobby(l);
    offices(l);
    laboratories(l);
    servers(l);
    garden(l);
    penthouse(l);
    level::homes::furnish(l);
    walls(l);
    upholster(l);
    garden_beds(l);
}

fn streets(l: &mut Level) {
    // The west alley: rubbish along the wall, and air conditioners overhead.
    put(l, 0., &[
        (Bag, -29.3, -12.1, 20.), (Bag, -28.7, -11.6, 95.), (Bag, -29.35, -11.4, 160.),
        (Can, -29.3, -14.2, E), (Carton, -28.6, -12.6, 25.), (Tyre, -29.5, -10.2, 96.),
        (Can, -29.3, -24.4, 70.), (Bag, -29.2, -25.3, 10.), (Carton, -28.5, -24.9, -20.),
        (Utility, -29.4, -35., E), (Utility, -29.4, -35.7, E), (Cabinet, -29.4, -48., E),
        (Bag, -19.0, -45.2, 40.), (Bag, -19.4, -44.6, 120.), (Can, -18.9, -46.4, W),
        (Can, -18.9, -64.2, W), (Bag, -19.1, -65.1, 75.), (Carton, -19.6, -64.4, 12.),
        (Carton, -19.6, -64.4, 30.), (Tyre, -18.8, -57.6, 84.), (Tyre, -19.0, -57.6, 95.),
        (Barrier, -25.6, -54.2, 12.), (Barrier, -22.6, -54.6, -8.),
        (Cement, -27.0, -61.6, 90.), (Cement, -27.0, -61.0, 84.), (Cement, -27.0, -61.3, 95.),
        (Handtruck, -26.7, -59.4, -60.), (Jerrycan, -27.2, -20.6, 20.), (Toolbox, -27.4, -15.5, -70.),
        (Barrier, -20.4, -33.6, 90.), (Can, -29.2, 3., E), (Bag, -29.2, 3.9, 30.), (Bag, -28.9, 5.2, 200.),
        (Crate, -29.3, 14.5, 80.), (Crate, -29.3, 14.5, 97.), (Tub, -29.2, 15.4, 8.),
        (Propane, -21.2, -9.9, 10.), (Propane, -21.6, -10.1, 100.), (Tyre, -20.9, 17.2, 88.),
    ]);
    put(l, 0., &[(Hydrant, -21.0, -26.4, 200.), (Hydrant, -20.6, 12.4, 90.), (Monobloc, -28.6, 16.6, 60.)]);
    for (y, z) in [(3.4, -47.2), (3.4, -57.2), (3.2, -64.6), (7.8, -60.4), (8.6, -45.2)] {
        place(l, Aircon, V(-18.8, y, z), W, 1.6);
    }
    // Between the stacks, where the night begins.
    put(l, 0., &[
        (Bag, -5.3, 12.4, 15.), (Bag, -5.6, 13.1, 100.), (Tyre, 5.6, 11.3, 60.), (Can, 5.8, 13.1, -80.),
        (Bag, 5.8, 12.3, 45.), (Carton, 5.7, 15.4, 8.), (Carton, 5.7, 15.4, 34.), (Barrier, -8.4, 19.6, 24.),
        (Barrier, 9.6, 20.2, -16.), (Can, -13.0, 18.2, 40.), (Bag, -13.8, 18.0, 5.), (Tyre, 13.6, 18.0, 5.),
        (Propane, -5.9, -0.8, 0.), (Crate, 5.8, -9.4, 80.), (Crate, 5.8, -9.4, 100.), (Tub, -5.9, -9.6, 4.),
        (Bag, 12., 3.6, 70.), (Bag, -12.2, 3.5, 20.), (Handtruck, 5.8, 4.9, -110.),
    ]);
    // The night market: stock behind the stalls.
    put(l, 0., &[
        (Carton, 22.4, -15.0, 6.), (Carton, 22.4, -15.0, 21.), (Tub, 22.4, -15.7, 4.), (Propane, 22.6, -12.9, 0.),
        (Crate, 22.4, -3.2, 85.), (Crate, 22.4, -3.2, 93.), (Crate, 22.4, -3.2, 78.), (Bag, 22.4, -1.0, 30.),
        (Tub, 22.4, 8.8, -3.), (Carton, 22.4, 9.7, 12.), (Propane, 22.6, 12.1, 0.), (Propane, 22.6, 12.5, 50.),
        (Carton, 29.9, -9.2, 90.), (Carton, 29.9, -8.6, 80.), (Carton, 29.9, -8.9, 97.), (Tub, 29.9, -6.7, 0.),
        (Propane, 29.7, 2.8, 0.), (Crate, 29.9, 3.7, 90.), (Crate, 29.9, 3.7, 82.), (Handtruck, 30.0, 6.4, W),
        (Tub, 29.9, 14.5, 5.), (Monobloc, 26.9, 6.6, 200.), (Monobloc, 21.6, -5.0, 70.), (Monobloc, 21.7, 13.2, 110.),
        (Hydrant, 20.4, -20.6, 40.), (Television, 28.4, 16.9, -100.), (Bag, 29.9, 16.9, 60.), (Can, 30.1, 18.6, W), (Bag, 30.2, 19.4, 10.),
        (Can, 30.1, -12.4, W), (Bag, 30.2, -11.6, 25.), (Chest, 30.2, -0.6, 90.), (Toolbox, 30.2, -0.8, 100.),
    ]);
    // What the stalls sell: radios, tools, tea, curios, boots and books.
    put(l, 0., &[
        (Crt, 28.35, 15.35, -80.), (Megaphone, 28.28, 16.0, -70.), (Cassette, 28.25, 14.55, -95.), (Searchlight, 28.3, 16.75, -60.), (Circuit, 28.95, 16.6, 10.), (Meter, 28.95, 17.1, -70.), (Alarm, 28.9, 15.0, -90.),
        (Toolbox, 23.35, 8.85, 95.), (Spray, 23.9, 9.4, 80.), (Spray, 23.7, 9.5, 95.), (Jerrycan, 23.3, 9.45, 85.),
        (Crate, 23.7, 10.7, 4.), (Meter, 23.2, 11.2, 100.),
        (Kettle, 28.35, 3.3, -60.), (Teaset, 28.35, 4.0, -88.), (Thermos, 28.9, 3.35, 0.), (Thermos, 28.95, 3.1, 40.), (Crate, 28.6, 4.75, 88.), (Kettle, 28.95, 5.15, 200.),
        (Bust, 23.4, -3.05, 90.), (Vase, 23.95, -2.75, 0.), (Horse, 23.2, -2.45, 70.), (Photocamera, 23.95, -2.1, 75.), (Photocamera, 23.9, -1.85, 110.), (Shark, 23.7, -1.4, 5.), (Duck, 23.25, -1.4, 60.),
        (Candles, 23.95, -0.85, 0.),
        (Boots, 28.25, -8.95, -80.), (Boots, 28.95, -9.0, -100.), (Suitcase, 28.75, -7.35, 88.), (Medkit, 28.25, -7.3, 92.),
        (Binder, 23.3, -14.9, 90.), (Binder, 23.3, -14.9, 104.), (Notebook, 23.9, -14.8, 80.), (Books, 23.3, -14.3, 92.), (Books, 23.95, -14.2, 85.), (Chess, 23.55, -13.55, 8.), (Photo, 23.15, -12.95, 80.),
        (Register, 23.85, -12.75, 80.),
    ]);
    // The forecourt is swept every morning. Only the barriers stay.
    put(l, 0., &[
        // Pictures of the missing, among the lights in front of the watch.
        (Photo, -5.9, -24.75, 186.), (Photo, -5.35, -24.9, 172.), (Photo, -4.75, -24.7, 190.), (Photo, -4.3, -24.5, 165.),
        (Anthurium, -6.7, -24.5, 40.), (Vase, -3.8, -24.8, 0.), (Candles, -5.05, -24.5, 0.),
        (Barrier, -17.4, -24.6, 5.), (Barrier, 17.2, -24.4, -6.), (Barrier, 19.4, -30.6, 88.),
        // Lights for the scaffolding, which nobody has switched on for months.
        (Floodlight, 21.6, -37.2, 215.), (Floodlight, 21.4, -46.6, -40.), (Toolchest, 19.3, -47.4, 80.), (Ladder, 19.4, -36.9, 95.),
        (Manhole, 27.4, -35.6, 30.), (Manhole, -4.2, -29.4, 0.), (Payphone, 19.0, -34.9, E),
        (Wetfloor, 3.4, -32.2, 20.),
    ]);
    // Rooftops of the stacks.
    for (y, list) in [
        (4., &[(Crate, -12.6, 15.8, 10.), (Tyre, 12.8, 12.1, 40.), (Tub, 7.4, 16.2, 86.), (Jerrycan, -7.3, 12.2, 30.)][..]),
        (8., &[(Propane, -17.7, 9.1, 0.), (Propane, -17.6, 8.6, 60.), (Can, 17.6, 9.2, W), (Bag, 17.5, 4.7, 20.)][..]),
        (12., &[(Toolbox, -12.8, 2.2, 35.), (Cement, 12.7, 2.0, 12.), (Cement, 12.7, 2.0, 4.), (Carton, 7.2, -2.3, 15.)][..]),
        (16., &[(Bag, -17.6, -9.2, 60.), (Jerrycan, 17.6, -5., W), (Crate, 12.4, -9.3, 5.)][..]),
        (20., &[(Tub, 12.7, -16.1, 20.), (Propane, -12.9, -16.3, 0.), (Propane, -12.5, -16.4, 30.)][..]),
    ] {
        put(l, y, list);
    }
}

fn undercity(l: &mut Level) {
    // The dead station, and the people who live in it.
    put(l, -6., &[
        (Crate, -36.0, -10.3, 15.), (Kettle, -36.0, -10.3, 60.), (Tub, -36.8, -7.0, 90.), (Carton, -36.0, -3.6, 80.),
        (Spray, -35.6, -7.4, 30.), (Bag, -36.9, -11.0, 0.), (Wheelchair, -35.2, -2.6, 140.),
        (RugRed, -34.3, -5.0, 82.), (SuitcaseB, -37.2, -3.0, E), (Suitcase, -35.3, -10.2, 96.), (Boots, -35.9, -11.5, 60.),
        (Bookshelf, -37.2, -1.7, E), (Cat, -36.0, -3.6, 70.), (Candles, -36.3, -6.8, 0.), (Mousetrap, -30.2, -9.1, 40.),
        (Can, -31.0, -14.9, E), (Bag, -30.7, -15.6, 10.), (Bag, -37.1, -25.2, 70.), (Bag, -35.8, -25.3, 160.),
        (Can, -36.5, -24.6, E), (Tyre, -36.7, -23.5, 100.), (Propane, -35.8, -20.0, 0.), (Crate, -32.2, -20.7, 80.),
        (Crate, -32.2, -20.7, 95.), (Handtruck, -30.1, -23.4, 40.), (Carton, -31.1, -9.0, 10.),
        (Barrier, -29.6, -2.6, 82.), (Cement, -31.1, -27.6, 5.), (Cement, -31.1, -27.6, -6.), (Cement, -30.5, -27.6, 2.),
        (Spray, -31.8, -18.0, 80.), (Can, -29.4, -29.2, S), (Crate, -35.9, -6.9, 5.), (Television, -35.9, -6.9, 60.),
        (Monobloc, -34.6, -8.0, -120.), (Monobloc, -34.9, -21.6, 160.), (Stool, -32.8, -22.4, 0.),
    ]);
    // Tea and spare parts, at the stall by the stairs.
    put(l, -6., &[
        (Kettle, -35.0, -19.75, 160.), (Circuit, -34.55, -19.75, 6.), (Medkit, -33.15, -20.33, 3.), (Spray, -34.45, -20.35, 0.),
    ]);
    // Maintenance corridor.
    put(l, -6., &[
        (Shelves, -27.4, -36.2, E), (Shelves, -27.4, -37.4, E), (Toolcart, -24.7, -33.2, W), (Toolbox, -24.7, -33.4, -100.),
        (Cement, -24.6, -38.0, 4.), (Cement, -24.6, -38.0, -5.), (Cement, -24.6, -37.2, 2.), (Utility, -27.4, -40.2, E),
        (Powerbox, -27.4, -34.4, E), (Tub, -20.0, -40.6, 85.), (Bag, -24.3, -43.4, 25.), (Jerrycan, -23.6, -43.6, 10.),
        (Jerrycan, -23.2, -43.6, -8.), (Crate, -22.2, -43.5, 4.), (Ladder, -24.8, -35.2, 85.),
    ]);
    // The generator hall.
    put(l, -6., &[
        (Rack, -17.4, -51.0, E), (Rack, -17.4, -50.0, E), (Shelves, -17.4, -40.0, E),
        (Chest, 6.0, -55.4, 0.), (Chest, 7.5, -55.4, 3.), (Chest, 6.1, -55.4, -4.), (Toolcart, 6.2, -46.6, 80.),
        (Toolbox, 6.2, -46.8, 95.), (Meter, 6.2, -46.3, 60.), (Jerrycan, -6.4, -55.6, 0.), (Jerrycan, -5.9, -55.6, 12.),
        (Jerrycan, -5.4, -55.6, -6.), (Propane, 11.5, -38.0, 0.), (Propane, 11.5, -37.5, 30.), (Propane, 11.1, -37.4, 60.),
        (Cement, 8.4, -37.0, 90.), (Cement, 8.4, -37.6, 86.), (Cement, 8.4, -37.3, 94.), (Utility, 11.5, -45.0, W),
        (Utility, 11.5, -44.3, W), (Cabinet, 11.5, -48.2, W), (Extinguisher, 11.6, -51.6, W), (Handtruck, 9.6, -37.0, -140.), (Cart, -10.2, -54.9, S),
        (Drill, 8.9, -55.4, 0.), (Toolchest, 10.1, -55.4, 3.), (Compressor, 10.4, -42.8, 6.), (Floodlight, 6.2, -37.0, 170.), (Stool, 5.0, -47.4, 20.), (Crt, 11.5, -48.2, -80.), (Monobloc, 9.8, -45.2, 100.),
        (Can, -12.6, -55.3, S), (Bag, -11.8, -55.4, 50.), (Tyre, 11.6, -41.0, 82.), (Tub, -13.4, -37.0, 88.),
        (Barrier, -4.6, -47.4, 90.), (Wetfloor, -5.0, -52.2, 30.), (Powerbox, 11.6, -49.4, W), (Drawers, -9.0, -55.5, S),
    ]);
    // Service rooms next to the stairs and the lift.
    put(l, -6., &[
        (Can, -17.3, -61.4, E), (Bag, -17.3, -60.5, 20.), (Carton, -12.6, -57.2, 5.), (Carton, -12.6, -57.8, -7.),
        (Carton, -12.6, -57.5, 12.), (Extinguisher, -12.5, -59.5, W), (Shelves, 12.6, -61.0, E), (Shelves, 12.6, -62.2, E),
        (Chest, 17.4, -57.0, 90.), (Crate, 17.5, -58.4, 88.), (Crate, 17.5, -58.4, 80.), (Tub, 17.5, -59.3, 0.),
        (Toolbox, 17.4, -57.2, 70.), (Handtruck, 13.0, -58.8, 70.), (Clock, 15., -52.4, N),
    ]);
}

/// The back corridor looks the same on every storey, down to the fire alarm.
fn corridor(l: &mut Level, y: f32) {
    put(l, y, &[
        (Extinguisher, -5.4, -61.5, S), (Firealarm, -4.9, -61.5, S), (Extinguisher, 13.1, -61.5, S), (Firealarm, 13.6, -61.5, S),
        (Extinguisher, -12.5, -63.4, W),
    ]);
}

/// Posters, notices and paint. All drawn by tools/draw_posters.py.
fn walls(l: &mut Level) {
    // The street: advertising by day, answers by night.
    put(l, 0., &[
        // West and east side of the tower, between the pilasters.
        (Curfew, -18.9, -36.2, W), (TagRemember, -18.9, -46.9, W), (LostCat, -18.9, -55.85, W), (Missing, -18.9, -56.6, W),
        (ForgetMore, -18.9, -57.4, W), (TagNull, -18.9, -66., W),
        (SellMemory, 18.9, -36.2, E), (Curfew, 18.9, -37.85, E), (TagUp, 18.9, -46.9, E), (LiveTwice, 18.9, -55.85, E),
        (LiveTwice, 18.9, -56.6, E), (TagWho, 18.9, -58.8, E), (Remembers, 18.9, -60.8, E), (LostCat, 18.9, -68.5, E),
        // The cooling stacks: one to a bay.
        (TagNull, -8.35, 17.6, S), (TagUp, 8.35, 17.6, S), (Missing, 19.2, 8.4, E), (SellMemory, 19.2, 5.4, E),
        (ForgetMore, 19.2, -5.2, E), (Remembers, 19.2, -8.8, E), (Missing, -19.2, 8.6, W), (TagKept, -19.2, -8.5, W),
        (Curfew, 5.9, 12.2, W), (LostCat, -5.9, 15.6, E),
    ]);
    // The station.
    put(l, -6., &[
        (TagKept, -37.4, -7., E), (Missing, -37.4, -11.9, E), (LostCat, -37.4, -16.4, E), (LiveTwice, -37.4, -18.6, E),
        (SellMemory, -37.4, -19.4, E), (TagWho, -37.4, -24.1, E), (Curfew, -30.4, -29.4, S), (Danger, -24., -29.4, S),
        (TagEye, -33.4, 0., N), (ForgetMore, -30.6, 0., N), (Remembers, -29.8, 0., N), (TagNull, -19.6, -24.6, W),
        // Below the tower.
        (Danger, -24.4, -35.4, W), (Recall, -27.4, -41.4, E), (TagUp, -10., -36.6, N), (Danger, -17.4, -45.6, E),
        (Danger, 11.4, -46.6, W), (Danger, 1.4, -36.6, N), (Recall, -17.4, -58.4, E), (Employee, -12.6, -60.6, W),
        (WeKeep, 17.4, -54.6, W),
    ]);
    // One notice for every storey, opposite the back stairs.
    for (y, notices) in FLOOR.iter().zip([[Recall, Danger], [Employee, ForgetMore], [Consent, Recall], [WeKeep, Danger], [Remembers, Recall]]) {
        put(l, *y, &[(notices[0], -2.6, -61.5, S), (notices[1], -10.6, -61.5, S), (notices[0], 10.2, -58.5, N)]);
        // What the law demands (blaze.rs, sprinkle.rs), in the back corridor of all of them.
        put(l, *y, &[(Firealarm, -1.75, -61.5, S), (Extinguisher, -1.3, -61.5, S)]);
    }
    // And on the way in, where there is wall to spare.
    for (y, x) in [(FLOOR[0], 15.0), (FLOOR[1], 10.6), (FLOOR[3], 14.6)] {
        put(l, y, &[(Firealarm, x, -45.6, S), (Extinguisher, x + 0.45, -45.6, S)]);
    }
    // The half landings of the back stairs, from the basement up. Nobody cleans
    // here, and nobody takes anything down.
    let mut from = UNDER;
    for (n, to) in FLOOR.into_iter().enumerate() {
        let half = (from + to) * 0.5;
        let list: &[_] = [
            &[(TagWho, -14.4, -69.3, S), (Bag, -12.9, -69.3, 30.), (Tyre, -16.6, -69.3, 8.)][..],
            &[(Recall, -13.4, -69.3, S), (Tub, -12.6, -69.4, 0.), (Wetfloor, -13.2, -69.2, 25.)],
            &[(TagUp, -14.6, -69.3, S), (Carton, -16.7, -69.4, 12.), (Carton, -16.7, -69.4, -8.)],
            &[(Employee, -16.6, -69.3, S), (Extinguisher, -13., -69.4, S)],
            &[(TagKept, -14.4, -69.3, S), (Chest, -16.6, -69.3, S), (Medkit, -16.6, -69.3, 14.)],
            &[(Remembers, -13.4, -69.3, S), (ForgetMore, -16.6, -69.3, S), (Bag, -17.2, -69.2, 70.)],
        ][n];
        put(l, half, list);
        from = to;
    }
    put(l, FLOOR[0], &[
        (WeKeep, -16.6, -45.6, S), (Remembers, 16.2, -45.6, S), (Curfew, -11.2, -57.5, S), (Recall, 5.4, -68.2, W),
        (Employee, 17.4, -58.8, W), (Danger, -4.6, -65.2, W),
    ]);
    put(l, FLOOR[1], &[
        (Employee, -14.7, -45.6, S), (WeKeep, 14.0, -45.6, S), (Recall, -9.6, -48.9, W), (ForgetMore, 15.6, -57.5, S),
        (SellMemory, -4.6, -66.6, W), (LiveTwice, -11.4, -65.2, E),
    ]);
    put(l, FLOOR[2], &[
        (Consent, -9.3, -45.6, S), (WeKeep, 9.3, -45.6, S), (Consent, -9.6, -49.2, W), (TagWho, -14.6, -50.6, N),
        (Consent, 17.4, -48., W), (Recall, 6.6, -65.6, E),
    ]);
    put(l, FLOOR[3], &[(Danger, -12.4, -45.6, S), (Danger, 12.4, -45.6, S), (Recall, -9.6, -47.8, W), (Employee, -3.4, -66.4, E)]);
    put(l, FLOOR[4], &[(Employee, 5.4, -63.6, W), (Remembers, 13.4, -68., W)]);
}

fn lobby(l: &mut Level) {
    put(l, FLOOR[0], &[
        (Doormat, 0., -35.3, 0.),
        // Reception. The staff stand behind it, to the north.
        (Laptop, -1.5, -43.6, N), (Papers, -0.4, -43.6, 86.), (Clipboard, 0.6, -43.5, 170.), (Thermos, 1.2, -43.8, 30.),
        (Lamp, 2.1, -43.6, 160.), (Notebook, -15.9, -40.5, 100.), (Wetfloor, -5.2, -45.2, 25.), (Clock, -14.6, -45.6, S),
        (Screen, 11.6, -36.0, 205.), (Potplant, -8.4, -45.4, 0.), (Potplant, 8.4, -45.4, 70.), (Potplant, -3.6, -34.7, 20.),
        (Potplant, 3.6, -34.7, 140.),
        // Security.
        (Papers, -16.62, -53.2, 4.), (Dartboard, -16.4, -46.6, N), (Thermos, -16.5, -52.55, 0.), (Clipboard, -16.55, -51.4, 80.), (Kettle, -12.5, -57.5, 20.),
        (Cabinet, -12.6, -57.4, S), (Drawers, -14.4, -57.4, S), (Chest, -9.6, -55.0, 90.), (Chest, -9.6, -55.0, 87.),
        (Medkit, -9.6, -55.2, 80.), (Crt, -14.2, -47.0, 170.), (Cabinet, -14.2, -46.6, N), (Crt, -14.75, -47.0, 185.), (Carton, -9.7, -47.6, 0.), (Extinguisher, -13.6, -46.6, N),
        // Café.
        (Coffee, 10.5, -57.1, S), (Kettle, 16.4, -56.6, W), (Thermos, 16.3, -55.7, 0.), (Thermos, 16.6, -55.5, 40.),
        (Crate, 17.5, -54.1, E), (Crate, 17.5, -54.1, 84.), (Crate, 17.5, -53.4, 95.), (Thermos, 12.25, -53.2, 70.),
        (Notebook, 11.85, -52.8, 100.), (Laptop, 15.0, -49.0, W), (Landscape, 13.2, -57.5, S), (Landscape, 12.2, -57.5, S),
        (Picture, 17.4, -47.6, W), (Wetfloor, 13.6, -55.6, 70.),
        // Corridor.
        (Handtruck, 7.2, -61.2, 15.), (Carton, 6.3, -61.4, 0.), (Carton, 6.3, -61.4, 20.),
        // Machine room.
        (Toolcart, -10.4, -69.3, S), (Toolbox, -10.7, -69.4, 10.), (Meter, -10.1, -69.3, -20.), (Jerrycan, -9.1, -69.5, 4.),
        (Rack, -4.6, -63.7, W), (Cement, -11.4, -63.0, 3.), (Cement, -11.4, -63.0, -6.), (Tub, -11.5, -64.2, 0.),
        (Powerbox, -11.4, -68.3, E),
        // Lockers.
        (Shelves, 1.1, -69.5, S), (Tub, -3.4, -64.2, 0.), (Carton, 5.5, -63.2, 5.), (Carton, 5.5, -63.8, -4.),
        (Carton, 5.5, -63.5, 9.), (Clock, 3.6, -62.5, N), (Thermos, 0.1, -66.4, 0.),
        // Stores.
        (Shelves, 6.6, -64.0, E), (Shelves, 6.6, -65.3, E), (Rack, 10.9, -69.4, S), (Chest, 13.4, -66.6, 90.),
        (Chest, 13.4, -66.6, 86.), (Carton, 13.5, -63.0, 0.), (Carton, 13.5, -63.6, 6.), (Carton, 13.5, -63.3, -5.),
        (Cement, 13.4, -68.1, 90.), (Cement, 13.4, -68.1, 97.),
    ]);
}

fn offices(l: &mut Level) {
    put(l, FLOOR[1], &[
        // Eight desks, eight habits. Everybody sits to the north of theirs.
        (Papers, -15.15, -43.0, 4.), (Thermos, -13.7, -43.2, 30.),
        (Lamp, -10.3, -42.95, 150.), (Notebook, -9.8, -43.2, N), (Binder, -8.7, -42.95, 12.), (Binder, -8.7, -42.95, 25.),
        (Laptop, 8.95, -43.0, N), (Clipboard, 10.25, -43.1, 165.),
        (Papers, 13.85, -43.0, -5.), (Thermos, 15.3, -43.25, 0.), (Binder, 15.3, -42.8, 5.),
        (Clipboard, -15.2, -37.6, 170.), (Thermos, -13.7, -37.7, 80.), (Binder, -14.8, -37.35, 20.),
        (Lamp, -10.3, -37.45, 200.), (Notebook, -9.8, -37.75, 186.), (Thermos, -8.7, -37.3, 0.),
        (Papers, 8.85, -37.5, 7.), (Kettle, 10.25, -37.4, 200.),
        (Lamp, 13.7, -37.45, 160.), (Binder, 15.3, -37.3, 0.), (Notebook, 14.1, -37.75, 176.),
        // The shared table.
        (Papers, -1.4, -40.2, 8.), (Clipboard, 0.45, -40.35, 185.), (Thermos, 1.6, -40.4, 0.), (Binder, 1.6, -39.6, 30.),
        // Filing along the partitions.
        (Drawers, -16.8, -45.4, S), (Drawers, -11.4, -45.4, S), (Cabinet, -12.8, -45.4, S), (Carton, -12.9, -45.6, 85.),
        (Drawers, 16.8, -45.4, S), (Cabinet, 13.0, -45.4, S), (Kettle, 12.8, -45.6, 10.), (Thermos, 13.2, -45.6, 0.),
        (Screen, -5.9, -36.0, 160.), (Potplant, 7.2, -45.4, 0.), (Potplant, -17.4, -40.2, 100.), (Potplant, 17.4, -40.2, 30.), (Clock, 15.0, -45.6, S), (Carton, 17.5, -35.0, 0.), (Carton, 17.5, -35.6, 8.),
        // Records.
        (Carton, -17.45, -48.6, 4.), (Carton, -17.45, -48.6, -5.), (Carton, -17.45, -49.2, 10.), (Carton, -9.6, -57.4, 0.),
        (Carton, -9.6, -56.8, 5.), (Carton, -9.6, -57.1, -6.), (Carton, -10.2, -57.4, 3.), (Lamp, -17.05, -52.7, 60.),
        (Binder, -16.5, -51.4, 95.), (Binder, -16.5, -51.4, 80.), (Papers, -11.4, -53.6, 60.), (Carton, -11.8, -49.6, 30.),
        (Handtruck, -9.7, -50.0, W),
        // The meeting room.
        (Screen, 16.8, -57.0, -45.), (Cabinet, 16.6, -46.6, N), (Kettle, 16.9, -46.4, 170.), (Food, 16.45, -46.4, 176.), (Papers, 13.1, -52.9, 84.),
        (Notebook, 13.0, -54.2, W), (Thermos, 13.0, -51.2, 0.), (Notebook, 14.2, -52.8, 85.), (Clipboard, 14.2, -50.9, 100.),
        (Clock, 17.4, -48.2, W), (Landscape, 11.4, -57.5, S), (Landscape, 13.6, -57.5, S),
        // Printing.
        (Carton, -9.9, -69.2, 90.), (Papers, -8.9, -69.2, 88.), (Papers, -7.6, -69.2, 95.), (Carton, -11.5, -68.9, 0.),
        (Carton, -11.5, -68.3, 4.), (Carton, -11.5, -68.6, -6.), (Drawers, -4.6, -64.4, W), (Tub, -11.5, -66.8, 0.),
        // Stationery.
        (Shelves, -0.9, -69.5, S), (Shelves, 0.4, -69.5, S), (Shelves, 1.7, -69.5, S), (Carton, 5.4, -69.4, 0.),
        (Carton, 5.4, -69.4, 12.), (Chest, -3.5, -65.0, 90.), (Carton, -3.5, -65.2, 80.),
        // Air and power.
        (Toolcart, 6.7, -66.4, E), (Toolbox, 6.7, -66.6, 100.), (Handtruck, 13.4, -63.4, W), (Ladder, 8.6, -69.2, 6.), (Crate, 13.5, -66.0, 90.),
        (Crate, 13.5, -66.0, 80.), (Powerbox, 13.5, -67.6, W),
    ]);
}

fn laboratories(l: &mut Level) {
    put(l, FLOOR[2], &[
        // Instruments along the wall behind the beds.
        (Cabinet, -16.4, -45.4, S), (Cabinet, -15.4, -45.4, S), (Cabinet, -11.6, -45.4, S), (Cabinet, -10.6, -45.4, S),
        (Cabinet, 10.6, -45.4, S), (Cabinet, 11.6, -45.4, S), (Cabinet, 15.4, -45.4, S), (Cabinet, 16.4, -45.4, S),
        (Microscope, -15.4, -45.6, 10.), (Circuit, -16.4, -45.6, 15.), (Medkit, -11.6, -45.6, 3.), (Meter, -10.6, -45.6, -15.),
        (Microscope, 10.6, -45.6, -12.), (Medkit, 11.6, -45.6, 0.), (Microscope, 15.4, -45.6, 5.), (Thermos, 16.4, -45.6, 0.),
        (Drawers, -13.5, -45.4, S), (Drawers, 13.5, -45.4, S), (Wheelchair, -17.0, -43.0, 70.), (Wheelchair, 2.7, -36.6, 200.),
        (Wheelchair, 16.9, -41.6, -80.), (Clipboard, 9.5, -37.4, 170.), (Clipboard, -5.0, -37.4, 185.),
        (Extinguisher, -4.4, -45.4, S),
        // The cells: a bucket each.
        (Tub, -17.4, -50.7, 4.), (Tub, -17.4, -54.7, 86.), (Tub, -12.5, -57.3, 0.),
        // Consent forms.
        (Papers, 13.2, -51.8, 92.), (Papers, 13.8, -51.8, 87.), (Clipboard, 13.1, -54.1, 80.), (Photocamera, 13.7, -53.6, -70.), (Thermos, 13.9, -49.8, 0.),
        (Clipboard, 13.1, -49.9, 100.), (Cabinet, 16.6, -46.6, N), (Drawers, 11.2, -57.4, S), (Drawers, 12.4, -57.4, S),
        (Portrait, 14.4, -57.5, S), (Carton, 9.6, -57.4, 4.), (Carton, 9.6, -57.4, -8.),
        // Project NULL.
        (Toolcart, -11.3, -64.6, E), (Microscope, -11.3, -64.9, 80.), (Circuit, -11.3, -64.3, 100.), (Medkit, -4.4, -66.4, 88.),
        (Cabinet, -4.6, -66.4, W), (Drawers, -4.6, -67.8, W), (Propane, -9.0, -68.2, 0.), (Wheelchair, -9.6, -62.9, 20.),
        (Clipboard, -7.7, -66.4, 30.), (Folding, -6.9, -68.9, 12.), (Barber, -10.2, -66.6, 60.), (Stool, -6.4, -65.0, 0.),
        // Records of those who agreed.
        (Shelves, 1.0, -69.5, S), (Shelves, 2.3, -69.5, S), (Carton, 5.4, -69.4, 0.), (Carton, 5.4, -68.8, 6.),
        (Carton, 5.4, -69.1, -4.), (Chest, -3.5, -64.6, 90.), (Papers, -3.5, -64.6, 85.),
        // They came in chairs. The chairs stayed.
        (Wheelchair, 7.0, -69.2, 4.), (Wheelchair, 8.1, -69.2, -5.), (Wheelchair, 9.2, -69.1, 8.), (Wheelchair, 10.4, -69.1, -14.),
        (Wheelchair, 7.1, -67.7, 12.), (Carton, 13.4, -63.9, 0.), (Carton, 13.4, -64.5, 5.), (Carton, 13.4, -64.2, -7.),
        (Tub, 13.4, -65.6, 0.), (Shelves, 13.4, -67.2, W),
    ]);
}

fn servers(l: &mut Level) {
    put(l, FLOOR[3], &[
        (Powerbox, -14.4, -45.4, S), (Powerbox, -13.6, -45.4, S), (Powerbox, 13.6, -45.4, S), (Powerbox, 14.4, -45.4, S),
        (Utility, -17.0, -45.4, S), (Utility, 17.0, -45.4, S), (Chest, 5.6, -44.9, 4.), (Laptop, 5.4, -44.9, 10.),
        (Meter, 6.0, -44.9, -20.), (Carton, -17.4, -35.0, 0.), (Carton, -17.4, -35.6, 7.), (Carton, -17.4, -35.3, -6.),
        (Crate, 17.4, -35.0, 5.), (Crate, 17.4, -35.0, -6.), (Handtruck, 17.3, -36.4, W),
        (Circuit, 9.8, -34.8, 20.),
        // Network control.
        (Laptop, -16.45, -51.8, E), (Thermos, -16.3, -53.7, 0.), (Circuit, -16.4, -54.2, 20.), (Meter, -16.3, -49.8, 80.),
        (Binder, -16.3, -52.5, 85.), (Papers, -12.55, -49.2, 3.), (Thermos, -12.3, -50.9, 0.), (Cabinet, -11.0, -57.4, S),
        (Drawers, -12.6, -57.4, S), (Kettle, -11.1, -57.6, 0.), (Carton, -14.2, -57.3, 80.), (Carton, -14.2, -57.3, 95.),
        (Clock, -13.6, -46.6, N), (Rack, -16.0, -46.6, N),
        // The core.
        (Clipboard, 12.75, -51.4, 90.), (Thermos, 12.7, -52.6, 0.), (Toolcart, 10.2, -57.3, S), (Toolbox, 9.9, -57.4, 15.),
        (Circuit, 10.5, -57.3, -10.), (Utility, 17.4, -47.4, W), (Utility, 17.4, -48.1, W), (Extinguisher, 9.6, -46.6, N),
        // Cooling.
        (Toolcart, -4.7, -65.0, W), (Toolbox, -4.7, -65.2, -95.), (Toolchest, -4.7, -68.6, W), (Jerrycan, -11.5, -69.0, 90.), (Jerrycan, -11.5, -68.6, 84.),
        (Tub, -11.5, -66.0, 4.), (Wetfloor, -8.6, -66.6, 40.), (Tub, 13.4, -69.3, 3.), (Propane, 6.5, -69.4, 0.),
        (Propane, 6.5, -69.0, 40.), (Cabinet, 13.4, -65.2, W), (Handtruck, 6.6, -66.6, E),
        // Spare parts.
        (Shelves, -3.3, -69.5, S), (Shelves, -2.0, -69.5, S), (Rack, -0.7, -69.4, S), (Rack, 0.4, -69.4, S),
        (Chest, 4.6, -69.4, 0.), (Chest, 4.6, -69.4, 4.), (Circuit, 4.4, -69.4, 30.), (Carton, -3.5, -64.4, 90.),
        (Carton, -3.5, -63.8, 84.), (Carton, -3.5, -64.1, 97.), (Laptop, 2.78, -69.4, 8.), (Cabinet, 2.6, -69.4, S),
    ]);
}

fn garden(l: &mut Level) {
    put(l, FLOOR[4], &[
        // The board meets here. Laptops face whoever sits behind them.
        (Papers, -13.0, -52.4, 88.), (Papers, -14.2, -52.4, 93.), (Laptop, -13.0, -49.7, E), (Laptop, -14.2, -55.0, W),
        (Notebook, -13.0, -55.0, E), (Vase, -13.6, -53.6, 0.), (Thermos, -14.3, -51.2, 0.), (Drawers, -10.4, -57.4, S),
        (Drawers, -16.8, -57.4, S), (Socrates, -13.6, -57.5, S), (Potplant, -17.3, -47.0, 0.), (Toledo, -13.4, -46.6, N),
        (Horse, -14.0, -54.6, 100.),
        // The bar.
        (RugRed, 11.6, -55.9, 0.), (Vase, 16.0, -54.6, 0.), (Shark, 16.0, -53.2, 8.), (Kettle, 16.0, -51.6, W), (Sofa, 11.6, -57.3, S),
        (Table, 11.6, -55.7, 90.), (Candles, 11.4, -55.7, 0.), (Armchair, 9.9, -54.3, 60.),
        (Fortune, 11.6, -57.5, S), (Wheat, 14.6, -57.5, S), (Urn, 9.6, -46.6, 0.),
        // Rooms for guests who are not expected to leave.
        (Drawers, -8.1, -69.5, S), (Armchair, -11.2, -64.6, 110.), (Picture, -11.5, -66.4, E), (Armchair, -4.9, -64.2, -120.),
        (Table, -4.9, -65.8, 4.), (Notebook, -4.9, -65.6, 70.), (Thermos, -4.8, -66.1, 0.),
        (Suitcase, -9.8, -69.4, 6.), (Boots, -9.7, -66.6, 200.), (RugLong, -8.0, -66.0, 0.),
        // The staff room.
        (Sofa, 1.0, -69.3, S), (Table, 1.0, -67.8, 86.), (Thermos, 0.7, -67.8, 0.), (Papers, 1.2, -67.8, 80.),
        (Armchair, -1.3, -67.6, 80.), (Clock, 5.0, -69.5, S), (Cabinet, -3.4, -65.6, E), (Kettle, -3.5, -65.25, 80.), (Microwave, -3.5, -65.85, E),
        (Drawers, 3.6, -69.5, S), (Ottoman, 2.9, -67.4, 30.), (Dartboard, 5.7, -64.6, W),
        // Housekeeping.
        (Shelves, 6.6, -64.2, E), (Shelves, 6.6, -65.5, E), (Tub, 6.5, -67.4, 0.), (Tub, 6.5, -68.2, 5.), (Wetfloor, 7.2, -69.3, 80.),
        (Wetfloor, 7.6, -69.4, 60.), (Crate, 13.5, -65.0, 90.), (Crate, 13.5, -65.0, 84.), (Handtruck, 13.4, -66.6, W),
        (Carton, 13.5, -63.4, 0.), (Carton, 9.4, -69.5, 88.), (Carton, 9.4, -69.5, 96.),
    ]);
}

fn penthouse(l: &mut Level) {
    // Velvet at every tall window, drawn back.
    for (x, z, way) in [
        (-9.75, -42.15, N), (-2.25, -42.15, N), (2.25, -42.15, N), (9.75, -42.15, N),
        (-10.85, -53.8, E), (-10.85, -45.75, E), (-10.85, -62.5, E), (-10.85, -59.4, E),
        (10.85, -53.8, W), (10.85, -48.2, W),
    ] {
        // They hang from rods (fittings.rs), not from the wall behind them.
        l.things.push(Thing { item: Curtain, p: V(x, FLOOR[5] + 1.84, z), turn: f32::to_radians(way), fit: Fit::Free });
    }
    put(l, FLOOR[5], &[
        // Elias Voss collects. Nobody visits.
        (RugGrey, -8.35, -45.9, 90.), (RugRed, 8.25, -45.3, 0.), (RugLong, 8.6, -52.6, 0.),
        (Chess, -6.8, -44.4, 12.), (Lounge, -7.0, -47.6, -110.), (Table, 8.4, -44.6, 90.),
        (Candles, 8.1, -44.6, 0.), (Notebook, 8.8, -44.6, 30.), (Armchair, 5.3, -45.4, 80.), (Ottoman, 7.6, -48.6, 20.),
        (Urn, -1.3, -42.5, 0.), (Urn, 1.3, -42.5, 0.), (Pillows, -9.9, -48.6, 70.),
        (Statue, -8.6, -53.6, 60.), (Island, -3.0, -57.6, S), (Rembrandt, 3.4, -57.6, S), (Pareja, 5.6, -57.6, S),
        (Drawers, -9.8, -57.5, S), (Cabinet, 9.8, -57.5, S), (Bust, 9.8, -57.6, 0.), (Vase, 10.1, -57.6, 0.),
        (Urn, 9.45, -57.6, 0.), (Extinguisher, 6.6, -57.6, S), (Firealarm, 7.0, -57.6, S),
        // The study.
        (RugRed, 0.9, -60.6, 180.), (Lamp, 1.95, -62.2, 200.), (Notebook, 0.9, -61.8, N), (Horse, -0.03, -61.75, 200.),
        (Photo, 0.45, -62.35, 130.), (Quill, 0.2, -63.5, S), (Vanitas, 1.7, -63.5, S),
        (Tallclock, -2.6, -62.6, E), (Books, 1.35, -62.35, 186.), (Lounge, -1.9, -60.0, 60.), (Sidetable, -2.5, -61.2, E), (Candles, -2.5, -61.2, 0.),
        (Picture, 4.6, -61.0, W),
        // The bedroom.
        (RugRed, -8.2, -60.6, 4.), (Folding, -9.6, -62.9, 40.), (Drawers, -3.5, -60.4, W), (Moon, -8.6, -63.5, S), (Ottoman, -8.4, -60.2, 6.),
        (Commode, -4.9, -58.5, N), (Mirror, -4.9, -58.5, N), (Photo, -5.3, -58.6, 200.), (Candles, -4.5, -58.6, 0.),
        (Strandgade, -9.6, -58.5, N), (Sidetable, -7.1, -63.5, S), (Alarm, -6.95, -63.55, 10.), (Photo, -7.25, -63.6, 60.),
        (Sidetable, -5.6, -63.5, S), (Bust, -5.6, -63.5, -20.),
        // The panic room: a week of supplies, unopened.
        (Rack, 5.6, -62.4, E), (Chest, 10.3, -61.0, 90.), (Chest, 10.3, -61.0, 87.), (Food, 10.3, -60.62, 4.), (Medkit, 10.3, -61.1, 95.),
        (Jerrycan, 6.2, -58.5, 0.), (Jerrycan, 6.65, -58.5, 10.), (Carton, 9.6, -58.6, 0.), (Carton, 9.6, -58.6, 8.),
        // The roof, where only mechanics come.
        (Toolcart, 12.2, -52.0, 85.), (Toolbox, 12.2, -52.2, 70.), (Jerrycan, 13.6, -43.0, 10.), (Tub, -12.2, -44.0, 5.),
        (Cement, -13.4, -47.0, 90.), (Cement, -13.4, -47.0, 84.), (Cabinet, -11.6, -52.0, W), (Utility, 11.6, -47.6, E),
        (Can, -2.8, -65.4, 10.), (Crate, 4.0, -67.4, 15.), (Handtruck, -4.6, -67.2, 60.),
    ]);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything about the lists that can be wrong, in words. Collected first,
    /// because one mistake at a time is a slow way to furnish a tower.
    #[test]
    fn everything_has_a_place() {
        let l = level();
        let mut wrong = Vec::new();
        let boxes: Vec<Block> = l.things.iter().map(Thing::bounds).collect();
        // Slightly smaller, because things lean on walls and on each other.
        let slim = |b: &Block| Block { p: b.p + Y * 0.012, h: V(b.h.0 * 0.86, (b.h.1 - 0.014).max(0.002), b.h.2 * 0.86), ..*b };
        for (n, (t, b)) in l.things.iter().zip(&boxes).enumerate() {
            let s = slim(b);
            // Shelves, planters and chairs hold what is theirs.
            if t.fit != Fit::Free {
                continue;
            }
            let mut say = |what: String| wrong.push(format!("{:?} at {:.2} {:.2} {:.2}: {what}", t.item, t.p.0, t.p.1, t.p.2));
            // Rugs lie under the furniture. Only walls may not stand on them.
            let flat = t.item.rest() == Rest::Flat;
            for w in l.w.iter().filter(|w| w.overlaps(s) && !(flat && w.h.1 < 1.3)) {
                // Its own collision box does not count.
                if w.kind != Kind::Prop || (w.p - b.p).len() > 0.01 {
                    let (a, z) = (w.p - w.h, w.p + w.h);
                    if !boxes.iter().any(|o| (o.p - w.p).len() < 0.01) {
                        say(format!("inside {:?} {:.1}..{:.1} {:.1}..{:.1} {:.1}..{:.1}", w.kind, a.0, z.0, a.1, z.1, a.2, z.2));
                    }
                }
            }
            let loose = |o: &usize| l.things[*o].fit == Fit::Free && l.things[*o].item.rest() != Rest::Flat;
            for (o, other) in boxes.iter().enumerate().take(n).filter(|(o, _)| !flat && loose(o)) {
                if slim(other).overlaps(s) {
                    say(format!("inside {:?} at {:.2} {:.2}", l.things[o].item, other.p.0, other.p.2));
                }
            }
            if t.item == Curtain {
                // Hangs from a rod.
            } else if matches!(t.item.rest(), Rest::Hung(_)) {
                // Something firm right behind all four corners.
                let back = V(t.turn.sin(), 0., t.turn.cos()) * -0.05;
                let side = V(t.turn.cos(), 0., -t.turn.sin()) * (t.item.size().0 * 0.45);
                for q in [side, side * -1.] {
                    if !l.w.iter().any(|w| firm(w) && w.holds(t.p + back + q)) {
                        say("hangs on nothing".into());
                    }
                }
            } else {
                // Something may stick out over an edge, but not tip over.
                let held = |q: &V| {
                    let q = t.p + *q - Y * (0.005 + PILE);
                    l.w.iter().any(|w| firm(w) && w.holds(q)) || boxes[..n].iter().any(|b| b.holds(q))
                };
                let feet = feet(t.item, t.turn);
                if feet.iter().filter(|q| held(q)).count() < 3 {
                    say("would tip over".into());
                }
            }
            for d in l.doors.iter().filter(|_| !flat) {
                let n = if d.shut.h.0 > d.shut.h.2 { Z } else { X };
                let way = Block { h: d.shut.h + n * 0.8, ..d.shut };
                if way.overlaps(s) {
                    say(format!("blocks the door at {:.1} {:.1}", d.shut.p.0, d.shut.p.2));
                }
            }
            for i in l.loot.iter().filter(|i| Block::new(i.p + Y * 0.12, V(0.1, 0.1, 0.1)).overlaps(s)) {
                say(format!("hides {:?}", i.item));
            }
            for d in l.devices.iter().filter(|d| Block::new(d.p, V(0.35, 0.3, 0.35)).overlaps(s)) {
                say(format!("covers the panel at {:.1} {:.1}", d.p.0, d.p.2));
            }
            let mut posts = l.cast.iter().flat_map(|s| &s.route);
            // Unless they are waiting to sit on it.
            let taken = l.seats.iter().any(|c| (c.p - t.p).flat().len() < 0.1);
            if !taken && t.item.size().1 > 0.3 && posts.any(|p| Block::new(p.p + Y * 0.9, V(0.4, 0.8, 0.4)).overlaps(s)) {
                say("stands where somebody waits".into());
            }
            for c in l.boxes.iter().filter(|c| Block::new(**c + Y * 0.4, V(0.4, 0.4, 0.4)).overlaps(s)) {
                say(format!("inside the crate at {:.1} {:.1}", c.0, c.2));
            }
        }
        assert!(wrong.is_empty(), "{} things are misplaced:\n{}", wrong.len(), wrong.join("\n"));
        assert!(l.things.len() > 300);
    }
}
