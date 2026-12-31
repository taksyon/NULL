//! The fifth floor: where Voss lives, and the roof around it: what stands where.
//!
//! The house is one hall with a floor of glass in the middle. The rooms in it are made by
//! furniture: a fire with a sofa in the north-west, a telescope at the west window, a piano in
//! the south-west, a game of chess in the south, the kitchen in the south-east and a table for
//! six in the east. Two real rooms lie behind the north wall, a study and a bedroom.
use super::*;
use crate::clutter::{put, Fit, Piece, Thing};

const Y5: f32 = 25.;
const N: f32 = 180.;
const S: f32 = 0.;
const E: f32 = 90.;
const W: f32 = -90.;

/// Below the ceiling.
const TOP: f32 = 29.7;
// The rooms as the lamps see them. They end just before the panes of the outer walls, because a
// pane that a lamp reaches mirrors it as a bright ball, however small the lamp is.
const LIVING: Rect = [-10.9, 10.9, -58.1, -42.1];
const STUDY: Rect = [-3.1, 5.1, -64.1, -58.];
const BEDROOM: Rect = [-10.9, -2.9, -64.1, -58.];

/// The chimney from the floor to the ceiling, and the ledge above the fire.
pub const CHIMNEY: (V, V) = (V(-10.45, Y5, -58.), V(-8.05, 29.6, -57.3));
pub const MANTEL: (V, V) = (V(-10.5, Y5 + 1.18, -57.3), V(-8., Y5 + 1.25, -57.05));
/// A board of stone on the north wall, below two of the old masters. The floor in front of that
/// wall is of glass, so nothing heavy stands there.
pub const CONSOLE: (V, V) = (V(3.85, Y5 + 0.80, -58.), V(6.05, Y5 + 0.86, -57.66));
/// Where the logs lie.
pub const EMBERS: V = V(-9.25, Y5 + 0.44, -57.56);
/// Table for six, and the counters of the kitchen.
pub const TABLE: (V, V) = (V(7.7, Y5, -52.5), V(8.9, Y5 + 0.76, -49.3));
pub const ISLAND: (V, V) = (V(7.5, Y5, -47.0), V(8.6, Y5 + 0.92, -44.3));
pub const COUNTER: (V, V) = (V(10.2, Y5, -45.92), V(10.85, Y5 + 0.92, -42.45));
pub const LARDER: (V, V) = (V(10.2, Y5, -47.72), V(10.85, Y5 + 2.5, -45.92));
/// The piano (grand.rs), and the little lamp on it.
pub const PIANO: (V, V) = (V(-8.95, Y5, -45.0), V(-6.8, Y5 + 1.0, -43.5));
pub const PIANO_LAMP: V = V(-7.03, Y5 + 1.335, -43.83);
pub const CHESSBOARD: (V, V) = (V(3.25, Y5, -44.5), V(4.05, Y5 + 0.56, -43.7));
/// Looks down into the streets.
pub const SPYGLASS: V = V(-10.05, Y5, -49.1);
/// Books from the floor to the ceiling, along the whole north wall of the study.
pub const SHELVES: (V, V) = (V(-2.85, Y5, -63.85), V(4.85, Y5 + 3.5, -63.47));
pub const TUB: (V, V) = (V(-10.62, Y5, -61.25), V(-9.8, Y5 + 0.58, -59.5));
/// The middle of the opening of the two lamps above the island.
pub const HOODS: [V; 2] = [V(8.05, Y5 + 1.98, -46.35), V(8.05, Y5 + 1.98, -44.95)];
/// The chandelier: the middle of its underside.
pub const CROWN: V = V(8.3, Y5 + 1.95, -50.9);
/// Candles that burn: the tip of the wick.
pub const WICKS: [V; 5] = [
    V(8.3, Y5 + 1.045, -51.35), V(8.3, Y5 + 1.115, -50.9), V(8.3, Y5 + 1.045, -50.45),
    V(-9.72, Y5 + 0.70, -59.62), V(-9.98, Y5 + 0.68, -59.54),
];

// --- The roof ---

/// The two boxes that blow air into the house, and the ducts from their tops into its walls.
/// Whoever climbs them stands within reach of the roof of the house.
pub const DUCTS: [(V, V); 2] =
    [(V(-13.85, 27.4, -44.95), V(-11.15, 27.9, -44.25)), (V(11.15, 27.4, -46.85), V(13.85, 27.9, -46.15))];
/// Hoods over shafts that let out the air of the kitchens and the bathrooms: the middle of the
/// foot, and how wide and high.
pub const HOODS_OUTSIDE: [(V, f32, f32); 8] = [
    (V(-7.4, Y5, -35.8), 0.8, 1.05), (V(-5.9, Y5, -35.5), 0.56, 0.80), (V(12.9, Y5, -36.1), 0.9, 1.15),
    (V(-16.7, Y5, -50.6), 0.66, 0.95), (V(-16.7, Y5, -52.2), 0.66, 0.90),
    // On top of the house itself: where the pipe of the kitchen hood comes out, and two for the
    // rooms in the north. The roof up there was a bare field, and they are something to crouch behind.
    (V(10.55, Y5 + 5., -44.45), 0.56, 0.90), (V(-1.6, Y5 + 5., -62.6), 0.7, 1.0), (V(0.1, Y5 + 5., -63.1), 0.5, 0.74),
];
/// Rolls of roofing felt on a pallet. They have been waiting for dry weather since spring.
pub const PALLET: (V, V) = (V(3.9, Y5, -36.4), V(5.1, Y5 + 1.16, -35.6));
/// A wooden reel with the rest of a cable. It is the only cover in front of the south door.
pub const REEL: (V, V) = (V(-3.4, Y5, -36.75), V(-2.3, Y5 + 0.80, -35.65));
/// Where the roof lamps shine from, and how far their pole stands beside them.
pub const POSTS: [(V, V); 4] = [
    (V(-14.5, 27.6, -38.), V(0., 0., 0.5)), (V(14.5, 27.6, -38.), V(0., 0., 0.5)),
    (V(14.5, 27.6, -54.), V(0.5, 0., 0.)), (V(-14.5, 27.6, -56.), V(-0.5, 0., 0.)),
];
/// A sheet of metal against the rain, behind the house, where the guards go to smoke.
pub const SHELTER: (V, V) = (V(-10.2, 27.32, -65.65), V(-6.9, 27.38, -64.15));
/// Red lamps that tell aircraft where the building ends.
pub const BEACONS: [V; 4] = [V(-17.55, 26.32, -34.1), V(17.55, 26.32, -34.1), V(17.55, 26.32, -69.55), V(-11.55, 26.32, -69.55)];

/// On top of the house (look_rooftop.rs): a cooling unit and the fan on it, a hatch, and a tray
/// of cables from the unit to the mast, low enough to step over.
pub const TOP_ROOF: [(V, V); 6] = [
    (V(-7.4, 30., -55.6), V(-5.6, 31.12, -54.5)), (V(-7.35, 31.12, -55.5), V(-6.45, 31.29, -54.6)),
    (V(4.6, 30., -50.9), V(5.6, 30.32, -49.9)),
    (V(-6.2, 30., -58.45), V(8.1, 30.2, -58.15)), (V(-6.2, 30., -58.15), V(-5.9, 30.2, -55.6)), (V(7.8, 30., -60.3), V(8.1, 30.2, -58.45)),
];
/// A low kerb around that roof, where the felt is turned up and ends under a cap of tin. As high as a
/// step, so nobody is held by it, and open where the ladder comes up at the back.
pub const TOP_KERB: [(V, V); 5] = [
    (V(-11.2, 30., -64.2), V(8.9, 30.28, -63.9)), (V(10.3, 30., -64.2), V(11.2, 30.28, -63.9)),
    (V(-11.2, 30., -42.1), V(11.2, 30.28, -41.8)),
    (V(-11.2, 30., -63.9), V(-10.9, 30.28, -42.1)), (V(10.9, 30., -63.9), V(11.2, 30.28, -42.1)),
];
/// The lamp on a pipe at the short side of that unit, above the heads. It used to sit 0.8 m over
/// the felt, and wet felt mirrors a lamp that close as a white spot brighter than the lamp.
pub const TOP_LAMP: V = V(-5.5, 32.25, -55.05);
/// Two more red lamps on the corners of that roof which look south, over the city and towards the
/// way out. Whoever steps out of the hatch sees them first, and between them where to go.
pub const TOP_BEACONS: [V; 2] = [V(-10.55, 30.56, -42.45), V(10.55, 30.56, -42.45)];

/// The dishes on that roof: foot, radius, the direction each looks in and how far up.
pub const TOP_DISHES: [(V, f32, f32, f32); 3] = [(V(-9.7, 30., -43.3), 0.95, -150., 32.), (V(-7.5, 30., -43.0), 0.60, -128., 40.), (V(9.9, 30., -43.4), 0.75, 118., 36.)];

/// Machines, shafts and poles: cover for whoever comes over the edge.
fn roof(l: &mut Level) {
    use Kind::*;
    for (low, high) in TOP_ROOF.into_iter().chain(TOP_KERB) {
        l.solid(Fitting, low, high);
    }
    // It lights the felt around the unit and nothing below the roof.
    glow(l, TOP_LAMP + X * 0.08, 0xffc890, 6.5, 0.4, [-11.2, 11.2, -64.2, -41.8]);
    let lamp = l.lamps.last_mut().unwrap();
    (lamp.min.1, lamp.max.1) = (30., 33.);
    // Nobody crouches inside a dish: the leg and the middle of the bowl are solid.
    for (foot, r, _, _) in TOP_DISHES {
        l.solid(Fitting, foot - V(0.5 * r, 0., 0.5 * r), foot + V(0.5 * r, r + 0.5, 0.5 * r));
    }
    for p in TOP_BEACONS {
        glow(l, p, 0xff2010, 3.4, 0.2, [-11.2, 11.2, -64.2, -41.8]);
        let lamp = l.lamps.last_mut().unwrap();
        (lamp.min.1, lamp.max.1) = (30., 32.5);
    }
    for (low, high) in DUCTS {
        l.solid(Fitting, low, high);
        // The piece that comes out of the machine.
        let x = if low.0 < 0. { low.0 } else { high.0 - 0.7 };
        l.solid(Fitting, V(x, 26.8, low.2), V(x + 0.7, low.1, high.2));
    }
    for (p, wide, tall) in HOODS_OUTSIDE {
        l.put(Fitting, p.0, p.1, p.2, V(wide, tall, wide));
    }
    l.solid(Fitting, PALLET.0, PALLET.1);
    l.solid(Fitting, REEL.0, REEL.1);
    l.solid(Fitting, SHELTER.0, SHELTER.1);
    for (p, beside) in POSTS {
        let foot = p + beside;
        l.put(Fitting, foot.0, Y5, foot.2, V(0.12, 2.9, 0.12));
    }
    // The two lamps beside the house end just before its panes. Otherwise each would hang in
    // them as a ball of light, larger than the lamp itself.
    for lamp in &mut l.lamps {
        if (lamp.p - POSTS[2].0).len() < 0.1 {
            lamp.min.0 = 11.08;
        } else if (lamp.p - POSTS[3].0).len() < 0.1 {
            lamp.max.0 = -11.08;
        }
    }
    let room = [-18.2, 18.2, -70.2, -33.];
    // Above the smokers, above the door to the stairs, and two of the beacons.
    shade(l, V(-8.5, 27.12, -64.45), 0xffa850, 5., 0.55, room);
    glow(l, V(-15., 27.72, -61.62), 0xd8e4e8, 4.5, 0.42, room);
    for i in [0, 2] {
        shade(l, BEACONS[i], 0xff2010, 4., 0.32, room);
    }
    // What falls out of the windows of the house, and only on what is in front of them.
    for (x, z, power) in WARM_PANES {
        let (low, high) = if z > -42.2 { (V(x - 4.6, 24.8, -41.86), V(x + 4.6, 29.5, -36.)) }
            else if x < 0. { (V(-16.5, 24.8, z - 5.), V(-11.16, 29.5, z + 5.)) }
            else { (V(11.16, 24.8, z - 5.), V(16.5, 29.5, z + 5.)) };
        glow(l, V(x, 27.5, z), 0xffa050, 6.2, power, room);
        let lamp = l.lamps.last_mut().unwrap();
        // A tube, because wet ground mirrors it as a streak and not as a spot.
        (lamp.min, lamp.max, lamp.form) = (low, high, Form::Tube);
    }
}

/// The middle of each lit window as seen from outside, and how much light comes out.
const WARM_PANES: [(f32, f32, f32); 6] =
    [(-7.6, -41.7, 0.42), (-3.6, -41.7, 0.36), (3.8, -41.7, 0.36), (7.8, -41.7, 0.55), (-11.3, -51.6, 0.45), (11.3, -50.4, 0.5)];

/// A lamp with a hat, that shines down.
fn glow(l: &mut Level, p: V, color: u32, reach: f32, power: f32, [w, e, n, s]: Rect) {
    l.lamps.push(Lamp {
        p,
        color,
        reach,
        power,
        circuit: Circuit::Penthouse,
        min: V(w, Y5 - 0.3, n),
        max: V(e, TOP, s),
        form: Form::Glow,
        flicker: 0.,
    });
}

/// A lamp with a shade of cloth, which lets light out above, below and through itself.
fn shade(l: &mut Level, p: V, color: u32, reach: f32, power: f32, room: Rect) {
    glow(l, p, color, reach, power, room);
    l.lamps.last_mut().unwrap().form = Form::Bulb;
}

pub fn change(l: &mut Level) {
    home(l);
    roof(l);
}

/// What the rooms are made of. The lamps are small and stand where somebody sits, so there is
/// always a dark way around them.
fn home(l: &mut Level) {
    use Kind::*;
    // The fire. The ledge above it is a step for whoever wants to climb.
    l.solid(Concrete, CHIMNEY.0, CHIMNEY.1);
    l.solid(Concrete, MANTEL.0, MANTEL.1);
    l.solid(Concrete, CONSOLE.0, CONSOLE.1);
    // The south side of the hall.
    l.solid(Desk, PIANO.0, PIANO.1);
    l.solid(Desk, CHESSBOARD.0, CHESSBOARD.1);
    l.put(Planter, 5.9, Y5, -42.85, V(1.4, 0.6, 1.));
    l.solid(Fitting, SPYGLASS - V(0.25, 0., 0.25), SPYGLASS + V(0.25, 1.4, 0.25));
    // The kitchen. Bar stools on the side of the guests, though there never are any.
    l.solid(Wood, LARDER.0, LARDER.1);
    l.solid(Desk, COUNTER.0, COUNTER.1);
    l.solid(Desk, ISLAND.0, ISLAND.1);
    for z in [-46.35, -45.2] {
        l.put(Seat, 7.08, Y5, z, V(0.4, 0.68, 0.4));
    }
    // The table, with six chairs.
    l.solid(Desk, TABLE.0, TABLE.1);
    for z in [-51.95, -50.9, -49.85] {
        for x in [7.3, 9.3] {
            l.put(Seat, x, Y5, z, V(0.5, 0.45, 0.5));
        }
    }
    // The study, and a bed for somebody who never came.
    l.solid(Wood, SHELVES.0, SHELVES.1);
    l.put(Bed, -4.32, Y5, -62.62, V(1.7, 0.55, 2.35));
    l.solid(Fitting, TUB.0, TUB.1);

    // --- Light ---
    // Fire needs no electricity (hearth.rs).
    l.lamps.push(Lamp {
        p: V(EMBERS.0, Y5 + 0.80, -57.12),
        color: 0xff8a3a,
        reach: 7.5,
        power: 0.85,
        circuit: Circuit::Street,
        min: V(LIVING[0], Y5 - 0.3, LIVING[2]),
        max: V(LIVING[1], TOP, LIVING[3]),
        form: Form::Bulb,
        flicker: FLAME,
    });
    // Beside the sofa, at the window, on the console.
    shade(l, V(-7.62, Y5 + 1.66, -53.62), 0xffb878, 6., 0.50, LIVING);
    shade(l, V(-10.35, Y5 + 1.28, -46.35), 0xffb878, 5.5, 0.40, LIVING);
    shade(l, V(4.92, Y5 + 1.34, -57.72), 0xffb878, 6., 0.45, LIVING);
    // On the piano, for the keys and the song.
    glow(l, PIANO_LAMP - Y * 0.02, 0xffbe7c, 3.2, 0.34, LIVING);
    // The faces on the north wall shine a little.
    shade(l, V(-3.0, Y5 + 2.0, -57.2), 0xd8b890, 3.6, 0.16, LIVING);
    // The table and the kitchen.
    shade(l, CROWN + Y * 0.42, 0xffcf9c, 7.5, 0.70, LIVING);
    // The director pours his drink right beside the first one: at full strength it burns out his
    // forehead.
    for (p, power) in HOODS.into_iter().zip([0.22, 0.44]) {
        glow(l, p + Y * 0.02, 0xffc890, 6., power, LIVING);
    }
    glow(l, V(10.52, Y5 + 1.50, -44.7), 0xffc890, 3., 0.35, LIVING);
    // The study and the bedroom.
    glow(l, V(2.0, Y5 + 1.02, -62.12), 0xffd29a, 5., 0.62, STUDY);
    shade(l, V(-2.55, Y5 + 1.28, -61.1), 0xffb878, 6.5, 0.55, STUDY);
    shade(l, V(-10.3, Y5 + 1.10, -63.5), 0xffb070, 6.5, 0.60, BEDROOM);
    shade(l, V(-6.62, Y5 + 1.3, -62.4), 0xa8c4c0, 3.4, 0.16, BEDROOM);
    shade(l, V(-9.85, Y5 + 0.80, -59.6), 0xff9a50, 3.2, 0.26, BEDROOM);
    // The city shines through the skylight. That needs no electricity in here.
    glow(l, V(0., 29.45, -43.4), 0x7c8cae, 9., 1.10, LIVING);
    l.lamps.last_mut().unwrap().circuit = Circuit::Street;
}

pub fn furnish(l: &mut Level) {
    use Piece::*;
    put(l, Y5, &[
        // Around the fire.
        (RugNight, -9.0, -55.05, 0.), (Clubsofa, -9.35, -53.3, N), (Lowtable, -9.25, -54.95, 0.), (Greenclub, -7.1, -55.35, -112.),
        (Nesttables, -7.05, -54.35, 80.), (Arclamp, -7.6, -53.2, N), (Candles, -10.38, -57.17, 0.), (Candles, -8.12, -57.17, 40.),
        (Island, -9.25, -57.2, S), (Candles, -9.75, -55.0, 0.), (Photo, -7.0, -54.3, -60.),
        // Strangers. He does not know their names, only what they saw.
        (Umbrella, -10.8, -56.5, E), (Rails, -10.8, -55.6, E), (Whitehorse, -10.8, -54.95, E),
        // At the west window: a chair, a lamp and a book in which he writes down who comes home.
        (RugGold, -9.0, -48.35, 90.), (Wingchair, -8.75, -48.2, -72.), (Reedlamp, -10.35, -46.35, 0.), (Sidetable, -9.35, -46.75, 200.),
        (Notebook, -9.35, -46.75, 30.), (Photocamera, -9.2, -46.7, -100.),
        // The south side.
        (Tallclock, -10.6, -44.1, E), (Nesttables, -10.25, -43.05, 90.), (Photo, -10.2, -43.1, 60.), (Candles, -10.4, -42.95, 0.),
        (RugBlood, 3.65, -44.1, 0.), (Chess, 3.65, -44.1, 12.), (Wingchair, 2.55, -44.05, 82.), (Greenclub, 4.85, -44.15, -95.),
        (Bust, -1.35, -42.45, N), (Urn, 1.35, -42.45, 0.), (RugRed, 0.2, -44.05, 183.),
        // The kitchen and the table.
        (Cutboard, 8.05, -44.85, 80.), (Goblets, 7.8, -46.5, 95.), (Copperpan, 10.5, -44.35, -60.), (Copperpot, 10.5, -44.98, 85.),
        (Kettle, 10.55, -43.4, W), (Teaset, 10.55, -42.85, W), (RugAsh, 8.3, -50.9, 90.),
        // The north wall.
        (Decolamp, 4.92, -57.82, 0.), (Blackvases, 5.7, -57.82, 6.), (Rembrandt, 4.27, -57.8, S), (Pareja, 5.57, -57.8, S),
        (Extinguisher, 6.6, -57.6, S), (Firealarm, 7.0, -57.8, S), (Drinkscabinet, 9.85, -57.6, S), (Wines, 9.75, -57.78, S), (Goblets, 9.95, -57.5, 5.),
        // The study.
        (RugRed, 0.9, -60.6, 180.), (Bankerlamp, 2.0, -62.2, 200.), (Notebook, 0.9, -61.75, N), (Horse, -0.03, -61.75, 200.),
        (Photo, 0.45, -62.35, 130.), (Books, 1.35, -62.35, 186.), (Swivelchair, 1.0, -61.25, 180.),
        (Wingchair, -1.9, -60.2, 60.), (Reedlamp, -2.55, -61.1, 0.), (Nesttables, -2.4, -59.1, 90.),
        (Vanitas, -2.8, -60.2, E), (Elephant, 4.75, -61.2, W), (Pier, 4.75, -60.3, W), (Quill, 2.9, -58.3, N),
        // The bedroom.
        (Nightstand, -10.3, -63.5, S), (Decolamp, -10.3, -63.5, 0.), (Alarm, -10.15, -63.4, 10.), (Nightstand, -5.5, -63.6, S), (Photo, -5.5, -63.6, 20.),
        (RugBlood, -8.4, -60.5, 4.), (Folding, -8.95, -60.75, 14.), (Moon, -8.6, -63.7, S), (Strandgade, -4.3, -63.7, S),
        (Commode, -4.9, -58.5, N), (Mirror, -4.9, -58.4, N), (Candles, -4.5, -58.6, 0.), (Drawers, -3.4, -60.2, W),
        // The panic room: a week of supplies, unopened.
        (Rack, 5.6, -62.4, E), (Chest, 10.3, -61.0, 90.), (Chest, 10.3, -61.0, 87.), (Food, 10.3, -60.62, 4.), (Medkit, 10.3, -61.1, 95.),
        (Jerrycan, 6.2, -58.5, 0.), (Jerrycan, 6.65, -58.5, 10.), (Carton, 9.6, -58.6, 0.), (Carton, 9.6, -58.6, 8.),
    ]);
    put(l, Y5, &[
        // The roof, where only mechanics come.
        (Toolcart, 12.2, -52.6, 85.), (Toolbox, 12.2, -52.8, 70.), (Jerrycan, 16.6, -57.9, 10.), (Cement, -13.4, -47.0, 90.), (Cement, -13.4, -47.0, 84.),
        (Utility, 11.6, -43.4, E), (Can, -4.4, -64.75, 10.), (Crate, 4.0, -67.4, 15.), (Handtruck, -4.6, -67.6, 60.), (Ladder, 12.4, -50.6, 80.),
        // Behind the house: a chair, a crate for a table, a tub for the ends of three hundred cigarettes.
        (Monobloc, -9.55, -64.8, 28.), (Crate, -8.75, -64.55, 6.), (Boombox, -8.0, -64.4, 4.), (Tub, -7.3, -64.75, 80.),
    ]);
    // The chandelier hangs from a chain that look_penthouse.rs draws.
    l.things.push(Thing { item: Chandelier, p: CROWN, turn: 0.3, fit: Fit::Instead });
    garden::off_the_panels(l, (Y5, TOP), [-10.95, 10.95, -63.95, -42.05]);
}
