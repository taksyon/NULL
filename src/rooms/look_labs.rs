//! The second floor: laboratories, cells, the consent room and Project NULL: what it looks like.
use super::*;
use parts::{soil, Mark};
use prints_map::*;

pub fn draws(b: &mut Builder, l: &Level, s: &Block) -> bool {
    airy::draws(b, l, s)
}

pub fn build(b: &mut Builder, l: &Level) {
    b.busy.extend(level::plans::gear::UNITS.iter().flat_map(|unit| unit.hides()));
    labware::build(b);
    custody::build(b);
    passages::build(b);
    stores::build(b);
    soil(b, l, MARKS);
    soil(b, l, &guides());
    soil(b, l, &levels());
}

/// The number of the floor at both ends of its corridor, for whoever comes from the stairs or out
/// of the lift.
fn levels() -> Vec<Mark> {
    let two = MARK_LEVELS.cell(0, 2, 1);
    vec![
        (two, V(16.8, 12.05, -59.95), E, (1.35, 1.8), 0., 0x6a2a20, 0.8),
        (two, V(-16.8, 12.05, -60.0), W, (1.35, 1.8), 0., 0x6a2a20, 0.8),
        // Wheels go in and out of the lift all night.
        (MARK_TRACK, V(16.1, 11., -63.4), DOWN, (4.6, 0.62), 88., HEEL, 0.6),
        (MARK_TRACK, V(15.7, 11., -61.8), DOWN, (4.2, 0.62), 118., HEEL, 0.6),
        (MARK_SCUFF, V(15., 10.5, -63.8), W, (2.6, 0.5), 0., HEEL, 0.7),
        (MARK_SCUFF, V(16., 10.55, -59.5), S, (3.0, 0.5), 1., HEEL, 0.7),
        (MARK_SCUFF, V(16.6, 10.5, -61.0), E, (2.2, 0.5), 0., HEEL, 0.7),
        (MARK_RUNS, V(16.6, 13.5, -62.4), E, (1.9, 2.2), 0., TEA, 0.7),
        (MARK_SPILL, V(16.9, 11., -63.6), DOWN, (1.2, 1.0), 70., TEA, 0.4),
        (MARK_HAND, V(14.98, 11.38, -65.), N, (0.19, 0.24), 6., HEEL, 0.7),
    ]
}
/// Two lines of paint lead through the corridor: the blue one to where people sign, the yellow
/// one to where it happens. In the theatre lines keep a way open for the stretchers, and say
/// where each chair has to stand.
fn guides() -> Vec<Mark> {
    let mut all = Vec::new();
    let mut line = |from: (f32, f32), to: (f32, f32), tint: u32| {
        let (dx, dz) = (to.0 - from.0, to.1 - from.1);
        let long = (dx * dx + dz * dz).sqrt();
        let n = (long / 1.9).ceil();
        for i in 0..n as i32 {
            let t = (i as f32 + 0.5) / n;
            // The picture lies the other way round every now and then, so that it never repeats.
            let turn = f32::atan2(-dz, dx).to_degrees() + if i * i % 3 == 1 { 180. } else { 0. };
            all.push((MARK_GUIDE, V(from.0 + dx * t, 11., from.1 + dz * t), DOWN, (long / n, 0.085), turn, tint, 0.6));
        }
    };
    let (blue, ochre) = (0x33536e, 0x8a6a22);
    line((-14.1, -60.50), (7.46, -60.50), blue);
    line((7.42, -60.46), (7.42, -48.04), blue);
    line((7.38, -48.0), (8.7, -48.0), blue);
    line((-14.1, -60.36), (-7.56, -60.36), ochre);
    line((-7.60, -60.40), (-7.60, -46.4), ochre);
    // And from the lift.
    line((15.72, -65.7), (15.72, -60.46), blue);
    line((15.76, -60.50), (7.46, -60.50), blue);
    line((15.58, -65.7), (15.58, -60.32), ochre);
    line((15.62, -60.36), (7.24, -60.36), ochre);
    line((7.28, -60.40), (7.28, -46.4), ochre);
    // The way between the two doors of the theatre, and on to both ends of it.
    for (from, to) in [(-16.3, -8.1), (-5.9, 5.9), (8.1, 12.9)] {
        line((from, -44.52), (to, -44.52), ochre);
    }
    line((-16.3, -42.60), (12.9, -42.60), ochre);
    // A place for each chair. The curtains hang above the lines between them.
    let grey = 0x6d706a;
    for (west, east) in [(-16.1, -11.85), (-11.65, -6.85), (-6.65, -3.0), (7.2, 11.4)] {
        line((west, -40.55), (east, -40.55), grey);
        line((west, -40.55), (west, -35.9), grey);
        line((east, -40.55), (east, -35.9), grey);
    }
    all
}

const N: V = V(0., 0., -1.);
const S: V = V(0., 0., 1.);
const E: V = V(1., 0., 0.);
const W: V = V(-1., 0., 0.);
const DOWN: V = V(0., -1., 0.);
/// Colours of what is left behind: old blood, tea and disinfectant, soot, bare plaster.
const BLOOD: u32 = 0x3a1410;
const TEA: u32 = 0x3a2c1c;
const SOOT: u32 = 0x0c0a09;
const BARE: u32 = 0xa8a498;
const HEEL: u32 = 0x141414;
const WORN: u32 = 0x9a968c;
/// Traces of what is done here every night, of those who had to wait, and of a fire.
const MARKS: &[Mark] = &[
    // The theatre: from the doors to the chairs, and what ran down beside them.
    (MARK_TRACK, V(-7.4, 11., -43.6), DOWN, (4.2, 0.62), 74., HEEL, 0.6),
    (MARK_TRACK, V(-10.6, 11., -40.6), DOWN, (4.6, 0.62), 28., HEEL, 0.6),
    (MARK_SCUFF, V(-7.0, 11., -44.7), DOWN, (2.4, 0.9), 4., HEEL, 0.6),
    (MARK_SCUFF, V(7.0, 11., -44.7), DOWN, (2.4, 0.9), -6., HEEL, 0.6),
    (MARK_SCUFF, V(-12.4, 11., -44.7), DOWN, (3.4, 0.7), 0., HEEL, 0.6),
    (MARK_SCUFF, V(14.0, 11., -41.9), DOWN, (2.6, 0.8), 60., HEEL, 0.6),
    (MARK_SPILL, V(-9.0, 11., -36.9), DOWN, (0.9, 0.8), 30., BLOOD, 0.5),
    (MARK_DROPS, V(-9.9, 11., -39.6), DOWN, (1.1, 1.1), 0., BLOOD, 0.5),
    (MARK_SPILL, V(-14.4, 11., -39.6), DOWN, (1.1, 0.9), 200., TEA, 0.45),
    (MARK_DROPS, V(-5.6, 11., -39.4), DOWN, (0.8, 0.8), 90., BLOOD, 0.5),
    (MARK_SPILL, V(2.6, 11., -41.0), DOWN, (1.7, 1.4), 120., TEA, 0.5),
    (MARK_SPILL, V(12.2, 11., -40.4), DOWN, (1.0, 1.3), 10., TEA, 0.4),
    (MARK_SPILL, V(-1.7, 11., -43.4), DOWN, (2.2, 1.8), 250., TEA, 0.55),
    (MARK_RUNS, V(-16.9, 13.4, -45.), N, (1.5, 1.7), 0., TEA, 0.7),
    (MARK_RUNS, V(14.7, 13.75, -45.), N, (1.7, 1.3), 0., TEA, 0.7),
    // The line around the scanner. Paint, so it takes no dye.
    (MARK_STRIPE, V(-1.60, 11., -42.0), DOWN, (1.80, 0.126), 180., WORN, 0.55),
    (MARK_LINE, V(0.20, 11., -42.0), DOWN, (1.80, 0.126), 180., WORN, 0.55),
    (MARK_STRIPE, V(2.00, 11., -42.0), DOWN, (1.80, 0.126), 0., WORN, 0.55),
    (MARK_STRIPE, V(-1.60, 11., -36.1), DOWN, (1.80, 0.126), 0., WORN, 0.55),
    (MARK_STRIPE, V(0.20, 11., -36.1), DOWN, (1.80, 0.126), 180., WORN, 0.55),
    (MARK_STRIPE, V(2.00, 11., -36.1), DOWN, (1.80, 0.126), 0., WORN, 0.55),
    (MARK_STRIPE, V(-2.46, 11., -41.06), DOWN, (1.88, 0.126), -90., WORN, 0.55),
    (MARK_LINE, V(-2.46, 11., -39.18), DOWN, (1.88, 0.126), -90., WORN, 0.55),
    (MARK_STRIPE, V(-2.46, 11., -37.10), DOWN, (1.88, 0.126), 90., WORN, 0.55),
    (MARK_STRIPE, V(2.86, 11., -41.06), DOWN, (1.88, 0.126), 90., WORN, 0.55),
    (MARK_LINE, V(2.86, 11., -39.18), DOWN, (1.88, 0.126), 90., WORN, 0.55),
    // The cells: days, a name, hands.
    (MARK_TALLY, V(-16.7, 11.28, -56.4), N, (1.9, 0.95), 1., BARE, 0.9),
    (MARK_WORDS, V(-16.4, 11.35, -52.4), N, (2.2, 0.83), -1., BARE, 0.9),
    (MARK_TALLY, V(-14.6, 11.2, -48.4), N, (0.9, 0.45), -3., BARE, 0.9),
    (MARK_HAND, V(-13., 11.35, -56.95), E, (0.20, 0.25), 8., BLOOD, 0.6),
    (MARK_HAND, V(-13., 11.30, -52.95), E, (0.20, 0.25), -12., HEEL, 0.7),
    (MARK_RUNS, V(-16.6, 12.9, -55.), S, (1.6, 1.9), 0., TEA, 0.7),
    (MARK_RUNS, V(-14.1, 13.4, -47.), S, (1.8, 2.1), 0., TEA, 0.7),
    (MARK_SPILL, V(-15.2, 11., -55.2), DOWN, (1.6, 1.3), 40., TEA, 0.5),
    (MARK_SPILL, V(-13.6, 11., -51.2), DOWN, (1.2, 1.0), 160., BLOOD, 0.5),
    (MARK_SCUFF, V(-13.0, 11., -52.0), DOWN, (1.8, 0.9), 0., HEEL, 0.6),
    (MARK_SCUFF, V(-13.0, 11., -56.0), DOWN, (1.8, 0.9), 8., HEEL, 0.6),
    // The corridor in front of them.
    (MARK_TRACK, V(-10.7, 11., -53.4), DOWN, (5.0, 0.62), 88., HEEL, 0.6),
    (MARK_SCUFF, V(-9.8, 11., -52.0), DOWN, (2.0, 0.8), 90., HEEL, 0.6),
    // In front of the Retriever nobody stands for longer than he has to.
    (MARK_STRIPE, V(-10.9, 11., -56.55), DOWN, (1.70, 0.12), 0., 0x8f7c2a, 0.55),
    (MARK_STRIPE, V(-10.9, 11., -56.36), DOWN, (1.70, 0.12), 180., 0x8f7c2a, 0.55),
    (MARK_DROPS, V(-10.8, 11., -56.0), DOWN, (1.1, 1.1), 120., BLOOD, 0.5),
    (MARK_SCUFF, V(-10.9, 11., -55.9), DOWN, (1.6, 0.8), 92., HEEL, 0.6),
    // Where they sign: the chair has been pushed back a few thousand times.
    (MARK_SCUFF, V(13.0, 11., -46.95), DOWN, (1.5, 0.7), 90., HEEL, 0.6),
    (MARK_SCUFF, V(10.4, 11., -48.0), DOWN, (2.2, 0.8), 0., HEEL, 0.6),
    (MARK_SPILL, V(15.2, 11., -47.6), DOWN, (1.2, 1.0), 70., TEA, 0.5),
    (MARK_HAND, V(14.35, 11.5, -48.), N, (0.19, 0.24), 5., HEEL, 0.7),
    (MARK_SPILL, V(11.1, 11., -51.6), DOWN, (0.8, 0.7), 10., TEA, 0.4),
    (MARK_RUNS, V(17., 13.95, -52.4), E, (1.6, 1.1), 0., TEA, 0.7),
    // The corridor: wheels, and the walls behind the trolleys.
    (MARK_TRACK, V(-3.2, 11., -59.6), DOWN, (5.6, 0.62), 2., HEEL, 0.6),
    (MARK_TRACK, V(3.6, 11., -60.2), DOWN, (5.2, 0.62), -3., HEEL, 0.6),
    (MARK_SCUFF, V(-7.4, 11., -52.2), DOWN, (2.6, 0.8), 80., HEEL, 0.6),
    (MARK_SCUFF, V(8.0, 11., -54.6), DOWN, (2.4, 0.8), 88., HEEL, 0.6),
    (MARK_SCUFF, V(-2.6, 10.52, -60.), N, (3.6, 0.55), 1., HEEL, 0.7),
    (MARK_SCUFF, V(6.0, 10.46, -60.), N, (3.2, 0.50), -1., HEEL, 0.7),
    (MARK_SCUFF, V(-13.2, 10.50, -60.), S, (3.4, 0.55), 0., HEEL, 0.7),
    (MARK_SCUFF, V(-7.6, 10.5, -49.4), W, (2.8, 0.5), 0., HEEL, 0.7),
    (MARK_RUNS, V(-13.4, 13.5, -60.), S, (2.2, 2.6), 0., TEA, 0.7),
    (MARK_SPILL, V(-12.9, 11., -58.9), DOWN, (1.9, 1.3), 10., TEA, 0.4),
    (MARK_RUNS, V(3.6, 13.6, -60.), N, (1.8, 1.9), 0., TEA, 0.7),
    (MARK_SPILL, V(8.2, 11., -53.3), DOWN, (0.6, 0.5), 60., TEA, 0.4),
    (MARK_DROPS, V(-1.6, 11., -60.9), DOWN, (1.2, 1.2), 30., BLOOD, 0.5),
    (MARK_HAND, V(-7.6, 11.42, -53.4), W, (0.19, 0.24), -10., HEEL, 0.7),
    // Project NULL: the fire began in the cabinets.
    (MARK_BURN, V(-9.9, 12.35, -68.), N, (5.4, 4.6), 0., SOOT, 0.95),
    (MARK_BURN, V(-6.2, 12.3, -68.5), N, (4.4, 4.5), 0., SOOT, 0.95),
    (MARK_BURN, V(-11., 12.2, -68.3), W, (3.2, 4.4), 0., SOOT, 0.95),
    (MARK_BURN, V(-5., 12.3, -69.0), E, (1.9, 4.5), 0., SOOT, 0.95),
    (MARK_BURN, V(-10.6, 11.7, -68.), N, (3.0, 3.3), 0., SOOT, 0.95),
    (MARK_BURN, V(-6.3, 11.8, -68.), N, (3.4, 3.4), 0., SOOT, 0.95),
    (MARK_BURN, V(-11., 11.5, -65.2), W, (3.8, 3.0), 0., SOOT, 0.95),
    (MARK_BURN, V(-11., 12.4, -66.6), W, (4.6, 4.4), 0., SOOT, 0.95),
    (MARK_BURN, V(-10.4, 11.6, -63.), S, (2.6, 3.1), 0., SOOT, 0.95),
    (MARK_BURN, V(-4.9, 11.9, -64.4), E, (2.6, 3.6), 0., SOOT, 0.95),
    (MARK_SPILL, V(-9.6, 12.5, -67.7), V(0., 1., 0.), (5.0, 4.4), 20., SOOT, 0.95),
    (MARK_SPILL, V(-6.2, 12.5, -67.9), V(0., 1., 0.), (4.4, 4.0), 140., SOOT, 0.95),
    (MARK_ASH, V(-10.2, 11., -67.6), DOWN, (3.6, 3.0), 0., 0x2a2622, 0.95),
    (MARK_ASH, V(-7.6, 11., -68.2), DOWN, (3.8, 3.0), 90., 0x2a2622, 0.95),
    (MARK_ASH, V(-6.0, 11., -67.4), DOWN, (2.6, 2.4), 200., 0x201c19, 0.95),
    (MARK_RUNS, V(-8.6, 13.4, -63.), S, (2.6, 2.4), 0., SOOT, 0.9),
    (MARK_TRACK, V(-8.3, 11., -63.9), DOWN, (2.8, 0.62), 86., SOOT, 0.8),
    (MARK_SCUFF, V(-7.2, 11., -65.8), DOWN, (2.4, 1.0), 40., SOOT, 0.8),
    (MARK_HAND, V(-9.2, 11.3, -63.), S, (0.20, 0.25), 10., SOOT, 0.9),
    (MARK_HAND, V(-8.95, 11.47, -63.), S, (0.20, 0.25), -14., SOOT, 0.9),
];

#[cfg(test)]
mod tests {
    use super::*;
    use level::plans::gear::{Unit, UNITS};

    /// All triangles of one piece, and those among them that are only drawn from nearby.
    fn weight(unit: &Unit) -> (usize, usize) {
        let mut b = Builder::default();
        labware::piece(&mut b, unit);
        serverware::piece(&mut b, unit);
        custody::piece(&mut b, unit);
        passages::piece(&mut b, unit);
        stores::piece(&mut b, unit);
        b.cells.iter().fold((0, 0), |(all, fine), (key, cell)| {
            let n = cell.batch.count() / 2;
            (all + n, fine + if key.1 >= fittings::FINE - 1 { n } else { 0 })
        })
    }

    #[test]
    fn no_piece_costs_more_than_a_person() {
        // Everything of a storey is in the picture at once when somebody looks down its length.
        for (storey, most) in [(2, 320_000), (3, 230_000)] {
            let mut far = 0;
            for unit in UNITS.iter().filter(|u| fittings::storey(u.at.1) == storey) {
                let (all, fine) = weight(unit);
                assert!(all > 0, "{:?} at {:?} is drawn by nobody", unit.what, unit.at);
                assert!(all < 60_000, "{:?} at {:?} has {all} triangles", unit.what, unit.at);
                far += all - fine;
            }
            assert!(far < most, "{far} triangles on storey {storey} without counting what is small");
        }
    }
    #[test]
    fn stains_and_lines_lie_on_something() {
        let l = level();
        let wrong = [parts::loose(l, MARKS), parts::loose(l, &guides()), parts::loose(l, &levels()), parts::loose(l, archive::MARKS)].concat();
        assert!(wrong.is_empty(), "{} hang in the air:\n{}", wrong.len(), wrong.join("\n"));
    }
    #[test]
    #[ignore = "prints a list"]
    fn how_heavy_every_piece_is() {
        let mut all: Vec<_> = UNITS.iter().map(|unit| (weight(unit), unit)).collect();
        all.sort_by_key(|a| a.0.0);
        for ((sum, fine), unit) in &all {
            println!("{sum:7} fine {fine:7}  {:?} storey {} z {}", unit.what, fittings::storey(unit.at.1), unit.at.2);
        }
        for storey in [2, 3] {
            let here = all.iter().filter(|a| fittings::storey(a.1.at.1) == storey);
            let (sum, fine) = here.fold((0, 0), |s, a| (s.0 + a.0.0, s.1 + a.0.1));
            println!("storey {storey}: {sum} triangles, {fine} of them only nearby");
        }
    }
}
