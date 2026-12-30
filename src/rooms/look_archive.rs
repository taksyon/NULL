//! The third floor: archive, network room and the core: what it looks like.
use super::*;
use parts::{soil, Mark};
use prints_map::*;

/// Cabinets, cooling machines and the core are drawn by serverware.rs, from the list in gear.rs.
/// The scanner of the second floor is on the same list.
pub fn draws(_b: &mut Builder, _l: &Level, s: &Block) -> bool {
    level::plans::gear::owns(s)
}

pub fn build(b: &mut Builder, l: &Level) {
    serverware::build(b);
    overhead::build(b, l);
    vents(b);
    soil(b, l, MARKS);
    let three = MARK_LEVELS.cell(1, 2, 1);
    soil(b, l, &[
        (three, V(16.8, 17.05, -59.95), X, (1.35, 1.8), 0., 0x8a7a2c, 0.8),
        (three, V(-16.8, 17.05, -60.0), X * -1., (1.35, 1.8), 0., 0x8a7a2c, 0.8),
    ]);
}

const DOWN: V = V(0., -1., 0.);
/// Wheels of the carts that bring new cabinets, coffee, and water below the cooling.
pub(super) const MARKS: &[Mark] = &[
    (MARK_TRACK, V(-3.4, 16., -44.2), DOWN, (5.0, 0.62), 8., 0x0e0e0e, 0.6),
    (MARK_TRACK, V(4.4, 16., -43.4), DOWN, (5.6, 0.62), 172., 0x0e0e0e, 0.6),
    (MARK_SCUFF, V(0.4, 16., -38.7), DOWN, (3.6, 1.0), 0., 0x0e0e0e, 0.6),
    (MARK_SCUFF, V(-6.2, 16., -40.6), DOWN, (3.0, 0.9), 88., 0x0e0e0e, 0.6),
    (MARK_SPILL, V(-1.9, 16., -41.7), DOWN, (1.3, 1.1), 50., 0x2a2018, 0.45),
    (MARK_SPILL, V(5.9, 16., -35.9), DOWN, (1.5, 1.2), 0., 0x2a2018, 0.45),
    (MARK_SPILL, V(-16.6, 16., -37.3), DOWN, (1.5, 1.3), 80., 0x1c2422, 0.12),
    (MARK_SPILL, V(16.5, 16., -37.2), DOWN, (1.6, 1.4), 200., 0x1c2422, 0.12),
    (MARK_SPILL, V(-15.3, 16., -53.2), DOWN, (0.9, 0.8), 30., 0x2a2018, 0.4),
    (MARK_SCUFF, V(-15.3, 16., -51.4), DOWN, (1.6, 0.9), 90., 0x0e0e0e, 0.6),
    (MARK_SCUFF, V(11.6, 16., -52.0), DOWN, (2.0, 1.0), 90., 0x0e0e0e, 0.6),
    (MARK_TRACK, V(10.8, 16., -54.4), DOWN, (4.0, 0.62), 60., 0x0e0e0e, 0.6),
    // Below the leak in front of the lift.
    (MARK_SPILL, V(15.9, 16., -64.0), DOWN, (2.3, 1.9), 20., 0x161d1e, 0.10),
    (MARK_SPILL, V(15.0, 16., -62.9), DOWN, (1.3, 1.0), 170., 0x161d1e, 0.14),
    (MARK_TRACK, V(16.0, 16., -61.8), DOWN, (4.6, 0.62), 96., 0x0e0e0e, 0.6),
    (MARK_RUNS, V(16.2, 18.4, -64.6), V(1., 0., 0.), (1.8, 2.3), 0., 0x2a2018, 0.6),
    (MARK_SCUFF, V(15.6, 15.5, -60.0), V(0., 0., 1.), (3.2, 0.5), 0., 0x0e0e0e, 0.7),
];

/// Between the fronts of the servers cold air comes up through tiles with holes. Whoever moved a
/// server took the nearest tile he could lift, so by now there is no order in them.
fn vents(b: &mut Builder) {
    let y = level::FLOOR[3] + 0.002;
    // One digit for each tile, two rows per aisle. In the first aisle some of them lie next to the
    // hole that somebody left open.
    let aisles = [(-13.8, ["000001101110011101", "000000110111101011"]), (13.2, ["011101100111011010", "110110111010011011"])];
    for (x0, rows) in aisles {
        for (j, row) in rows.into_iter().enumerate() {
            for i in row.bytes().enumerate().filter(|tile| tile.1 == b'1').map(|tile| tile.0) {
                let mid = V(x0 + 0.6 * j as f32 + 0.3, y, -45.0 + 0.6 * i as f32 + 0.3);
                carpenter::Bench::new(b, mid, 0.).stick(TILE_VENT, O, (X * 0.6, Z * -0.6), 0xffffff, 1.);
            }
        }
    }
}
