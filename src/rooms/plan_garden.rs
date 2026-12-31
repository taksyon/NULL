//! The fourth floor: garden, boardroom, bar, bridge and vault: what stands where.
use super::*;
use crate::clutter::{put, Fit, Piece, Rest, Thing};

const Y4: f32 = 20.;
const N: f32 = 180.;
const S: f32 = 0.;
const W: f32 = -90.;
const E: f32 = 90.;

/// The basin among the planters. Nothing grows in it.
pub const BASIN: V = V(6., Y4, -40.);

/// A small warm lamp with a hat, that shines down. What it looks like is in look_garden.rs.
fn glow(l: &mut Level, p: V, color: u32, reach: f32, power: f32, room: Rect) {
    let [w, e, n, s] = room;
    l.lamps.push(Lamp {
        p,
        color,
        reach,
        power,
        circuit: Circuit::Garden,
        min: V(w, Y4 - 0.2, n),
        max: V(e, 24.7, s),
        form: Form::Glow,
        flicker: 0.,
    });
}
/// The same with a shade of cloth, which lets light out above, below and through itself.
fn shade(l: &mut Level, p: V, color: u32, reach: f32, power: f32, room: Rect) {
    glow(l, p, color, reach, power, room);
    l.lamps.last_mut().unwrap().form = Form::Bulb;
}
// The rooms as the lamps see them. They end just before the panes of their windows, because a
// pane that a lamp reaches mirrors it as a bright ball, however small the lamp is.
const BOARDROOM: Rect = [-17.9, -9.05, -58.1, -45.9];
const BAR: Rect = [9.05, 17.9, -58.1, -45.9];
const GARDEN: Rect = [-17.9, 17.9, -46.1, -34.05];

/// Where the light of the hall falls into the dark end of the bar.
pub const SPILL: V = V(9.7, Y4 + 2.35, -50.8);
/// The lamps above the counter: the middle of the opening of each bell.
pub const BELLS: [V; 3] = [V(15.72, 22.30, -53.9), V(15.72, 22.30, -52.), V(15.72, 22.30, -50.1)];
/// The long lamp above the table of the board.
pub const BEAM: V = V(-13.6, 22.12, -52.4);
/// Lamps on short stems among the leaves, at the edge of the paths: where the light comes out.
pub const STEMS: [V; 8] = [
    V(-15.4, 21.02, -41.95), V(-11.6, 21.02, -38.05), V(-6.55, 21.02, -38.2), V(-5.45, 21.02, -41.9),
    V(11.7, 21.02, -41.95), V(15.3, 21.02, -38.05), V(-13.9, 21.02, -36.95), V(13.4, 21.02, -43.05),
];

/// Small tins below the ceiling that shine straight down.
pub const SPOTS: [V; 4] = [V(6., 24.28, -41.2), V(6., 24.28, -38.8), V(-6., 24.28, -40.), V(-1.6, 24.28, -36.4)];

/// The table of the clerk in front of the vault, and the lamps above the two plaques.
pub const BOOTH: (V, V) = (V(-4.70, Y4, -19.65), V(-4.06, Y4 + 0.78, -18.35));
pub const PLAQUES: [V; 2] = [V(-3., 21.64, -15.27), V(3., 21.64, -15.27)];

/// The terrace with the vault. Its neon lights what is around it, like any other lamp.
fn terrace(l: &mut Level) {
    l.solid(Kind::Fitting, BOOTH.0, BOOTH.1);
    let place = [-5.5, 5.5, -21., -10.5];
    let mut lamp = |p: V, color: u32, reach: f32, power: f32| {
        shade(l, p, color, reach, power, place);
        let lamp = l.lamps.last_mut().unwrap();
        // It belongs to the street: the power of the tower does not reach this far.
        (lamp.circuit, lamp.min.1, lamp.max.1) = (Circuit::Street, 19.7, 25.6);
    };
    // The tubes are long, so each has two lamps.
    for (x, y) in [(-3.70, 21.6), (3.70, 21.6), (-3.70, 23.7), (3.70, 23.7)] {
        lamp(V(x, y, -19.9), 0xff4a90, 5.2, 0.24);
    }
    lamp(V(0., 22.6, -19.75), 0xffb45c, 5.5, 0.30);
    lamp(V(-4.42, 21.06, -19.15), 0xffd9a0, 3.2, 0.34);
    for p in PLAQUES {
        lamp(p, 0xffc890, 2.6, 0.26);
    }
    // The upper part of the ring is a line of light and not a point: it leaves streaks on the
    // steel and on the wet ground.
    lamp(V(0., 24.95, -19.95), 0xffb45c, 6., 0.42);
    l.lamps.last_mut().unwrap().form = Form::Tube;
}

pub fn change(l: &mut Level) {
    terrace(l);
    // The boardroom has one long lamp above its table, two small ones on the sideboards and a
    // tall one in the corner. What lies between them stays dark.
    for z in [-54.1, -52.4, -50.7] {
        glow(l, V(BEAM.0, BEAM.1 - 0.02, z), 0xffcf9c, 8., 0.62, BOARDROOM);
        l.lamps.last_mut().unwrap().form = Form::Tube;
    }
    shade(l, V(-16.75, Y4 + 1.42, -46.4), 0xffb878, 5.5, 0.48, BOARDROOM);
    // A twin of it by the door, and a tall one where the chairman lets people wait.
    shade(l, V(-10.75, Y4 + 1.42, -46.4), 0xffb878, 5., 0.42, BOARDROOM);
    shade(l, V(-9.95, Y4 + 1.28, -57.2), 0xffb878, 6.5, 0.46, BOARDROOM);
    // The bar: three bells above the counter, light behind the bottles, one lamp to read by.
    for p in BELLS {
        glow(l, p + Y * 0.03, 0xffc288, 6., 0.52, BAR);
    }
    for z in [-53.6, -50.4] {
        glow(l, V(17.02, Y4 + 1.62, z), 0xff9a4a, 4.2, 0.42, BAR);
    }
    shade(l, V(9.95, Y4 + 1.28, -57.1), 0xffb878, 7., 0.52, BAR);
    // Its far end is where one hides. A trace of the cold light of the hall comes in through the
    // opening there: enough to tell the wall from the floor, too little for a guard to see by.
    glow(l, SPILL, 0xa9c4cf, 7.5, 0.14, BAR);
    // Somebody in the guest room cannot sleep in the dark.
    shade(l, V(-6.6, Y4 + 1.06, -69.55), 0xffb878, 5., 0.42, [-12., -4., -70., -62.]);
    // The garden: low lamps between the leaves.
    for p in STEMS {
        glow(l, p, 0xffc890, 5.2, 0.42, GARDEN);
    }
    // The gardener needs to find his tools: a lamp on the wall behind the boardroom.
    glow(l, V(-12.55, Y4 + 1.80, -45.34), 0xffb878, 6., 0.62, GARDEN);
    // Above the basin and above the two trees by the bridge: tins in the ceiling (SPOTS).
    for p in SPOTS {
        glow(l, p - Y * 0.04, 0xffdcb4, 8., 0.85, GARDEN);
    }
}

/// Pictures and lamps hang on the panels, which stand in front of the bare wall.
pub(super) fn off_the_panels(l: &mut Level, y: (f32, f32), [w, e, n, s]: Rect) {
    for t in l.things.iter_mut().filter(|t| matches!(t.item.rest(), Rest::Hung(_)) && t.item != Piece::Curtain) {
        if t.p.0 > w && t.p.0 < e && t.p.1 > y.0 && t.p.1 < y.1 && t.p.2 > n && t.p.2 < s {
            t.p = t.p + V(t.turn.sin(), 0., t.turn.cos()) * 0.024;
        }
    }
}

pub fn furnish(l: &mut Level) {
    use Piece::*;
    put(l, Y4, &[
        // The board: water, paper and one cigar for eight people and their chairman.
        (Sideboard, -16.6, -46.36, N), (Sideboard, -11.2, -46.36, N), (Decolamp, -16.75, -46.4, 0.),
        (Socrates, -13.9, -46.2, N), (Blackvases, -11.5, -46.4, 170.), (Decolamp, -10.75, -46.4, 0.),
        (Reedlamp, -10.25, -57.4, 0.),
        (Papers, -13.2, -53.3, 86.), (Papers, -14.1, -49.9, 95.),
        (Notebook, -14.15, -54.9, W), (Notebook, -13.0, -49.75, 80.), (Potplant, -17.2, -57.2, 0.),
        // The bar and the people who wait in it.
        (Reedlamp, 9.65, -57.3, 0.), (Greenclub, 10.2, -55.5, 60.), (Wingchair, 13.0, -56.6, -40.),
        (Nesttables, 11.5, -56.4, 20.), (Candles, 11.35, -56.45, 0.), (RugBlood, 11.6, -55.9, 8.),
        (Bartrolley, 14.6, -57.5, S), (Fortune, 11.6, -57.8, S), (Shark, 16.05, -54.45, 8.),
        // Where the gardener works: along the wall between the tap and the valves.
        (Armlamp, -12.55, -45.75, S), (Gardenhose, -14.3, -45.75, S), (Compost, -13.55, -45.55, 6.), (Woodtub, -12.75, -45.52, 0.),
        (Claypot, -12.1, -45.68, 40.), (Claypot, -11.74, -45.62, 0.), (Claypot, -12.02, -45.32, 80.), (Claypot, -12.75, -45.52, 15.),
        (Wateringcan, -13.2, -44.98, 70.),
    ]);
    // In front of the vault: the clerk's table, the owner twice, and what people left.
    put(l, BOOTH.1.1, &[(Bankerlamp, -4.46, -19.15, 90.), (Notebook, -4.32, -18.68, 84.)]);
    put(l, Y4 + 2., &[(Bust, -3.0, -16.02, S), (Bust, 3.0, -16.02, S)]);
    put(l, Y4, &[(Photo, -2.72, -15.33, 8.), (Photo, -3.20, -15.35, -12.), (Candles, -3.46, -15.30, 0.)]);
    // The rooms behind the corridor: what somebody unpacks who stays longer than planned.
    put(l, Y4, &[
        (Nightstand, -9.35, -69.55, S), (Nightstand, -6.65, -69.55, S), (Candles, -9.3, -69.6, 0.), (Decolamp, -6.6, -69.6, 20.),
        (Whitehorse, -4.1, -67.2, W), (Pier, -11.9, -65.4, E),
    ]);
    // On the table where the staff eat.
    put(l, Y4 + 0.76, &[(Thermos, 1.62, -65.02, 30.)]);
    for [w, e, n, s] in [BOARDROOM, BAR, [-12., 6., -70., -62.]] {
        off_the_panels(l, (Y4, 24.5), [w, e, n - 0.3, s + 0.3]);
    }
    // What stands in the earth of the beds: a spade that will be needed again, stones with moss.
    for (item, x, z, sink, degrees) in [
        (Spade, -11.5, -42.05, 0.24, 20.), (Mossstone, -14.9, -42.75, 0.10, 100.), (Mossstone, -12.0, -37.2, 0.12, 200.),
        (Mossstone, 14.6, -42.1, 0.10, 10.), (Mossstone, 11.9, -37.8, 0.13, 70.), (Mossstone, -6.1, -41.2, 0.08, 95.),
    ] {
        l.things.push(Thing { item, p: V(x, Y4 + 0.52 - sink, z), turn: f32::to_radians(degrees), fit: Fit::Planted });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The west end of the bar was black on the screen. It got a trace of light, and has to stay
    /// what it was for the rules: the darkest place of the storey, far below the counter.
    #[test]
    fn the_dark_end_of_the_bar_is_dim_but_not_black() {
        let g = crate::Game::new();
        let l = crate::level::level();
        let spill = l.lamps.iter().find(|lamp| lamp.p == SPILL).expect("the spill of light is gone");
        assert!(spill.power < 0.15, "that is a lamp, not a trace");
        let (hide, counter) = (g.lamplight(V(11., Y4 + 1., -48.5), &g.w), g.lamplight(V(14.5, Y4 + 1., -52.), &g.w));
        println!("where one hides {hide:.2}, at the counter {counter:.2}");
        assert!(hide > 0.06 && hide < 0.16, "{hide}");
        assert!(counter > 3. * hide, "{counter} at the counter, {hide} in the dark");
    }
}
