//! On what broken glass can land: the parts of furniture, machines and buildings that are
//! really there for the eye.
//!
//! For everybody who walks around, a table is a box that nobody can pass. A splinter knows
//! better: it lands on the board, or it falls past it onto the floor. If all boxes counted,
//! glass would lie in the air above every armchair. If none of them did, a shop window would
//! fall through the chest that stands behind it. So shards.rs asks here.
use super::*;
use backrooms::{Unit, What};
use clutter::{Piece, Thing};
use level::plans::gear::{Gear, UNITS};
use level::{eastside, westside};
use std::sync::OnceLock;

/// What is there of a box.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    /// All of it.
    Full,
    /// A board on top of something that hardly counts, so thick.
    Board(f32),
    /// Something to sit on: this part of the height, the rest is a back or nothing.
    Seat(f32),
    /// A bonnet, a roof and a boot.
    Car,
    /// Poles, wires, or a shape that has nothing to do with a box.
    Open,
}

/// The parts of a solid that glass can land on, by their lowest and highest corners.
pub fn parts(b: &Block) -> Vec<(V, V)> {
    use Kind::*;
    let (low, high) = (b.p - b.h, b.p + b.h);
    let shape = match b.kind {
        Ground | Stack | Concrete | Steel | Panel | Marble | Carpet | Wood | Tile | Brick | Grid | Glass | Vault | Desk | Duct | Beam | City => Shape::Full,
        Rack | Machine | Bed => Shape::Full,
        Seat if b.h.0.max(b.h.2) > 0.4 => Shape::Seat(0.62),
        Planter => return trough(low, high),
        Fitting => fitting(b),
        Prop => prop(b),
        _ => Shape::Open,
    };
    match shape {
        Shape::Full => vec![(low, high)],
        Shape::Board(thick) => vec![(V(low.0, high.1 - thick, low.2), high)],
        Shape::Seat(part) => vec![(low, V(high.0, low.1 + (high.1 - low.1) * part, high.2))],
        Shape::Car => {
            let long = if b.h.0 > b.h.2 { X } else { Z };
            let size = high - low;
            let roof = long * (size.dot(long) * 0.26) + (V(1., 0., 1.) - long) * 0.16;
            vec![(low, high - Y * (size.1 * 0.36)), (low + roof, high - roof - Y * 0.03)]
        }
        Shape::Open => Vec::new(),
    }
}

/// A box of earth: its rim, and what is in it.
fn trough(low: V, high: V) -> Vec<(V, V)> {
    let (rim, deep) = if eastside::inside(low) { (0.05, 0.08) } else { (0.09, 0.07) };
    vec![
        (low, high - Y * deep),
        (low, V(high.0, high.1, low.2 + rim)),
        (V(low.0, low.1, high.2 - rim), high),
        (V(low.0, low.1, low.2 + rim), V(low.0 + rim, high.1, high.2 - rim)),
        (V(high.0 - rim, low.1, low.2 + rim), V(high.0, high.1, high.2 - rim)),
    ]
}

/// Is this the box with these corners?
fn same(b: &Block, (low, high): (V, V)) -> bool {
    (b.p - b.h - low).abs().len() < 0.01 && (b.p + b.h - high).abs().len() < 0.01
}
/// Large furniture. Those who draw it know what it looks like.
fn fitting(b: &Block) -> Shape {
    use eastside::Fit;
    if let Some((fit, ..)) = eastside::FITTED.iter().find(|(_, low, high)| same(b, (*low, *high))) {
        return match fit {
            Fit::Table => Shape::Board(0.04),
            Fit::Shelf | Fit::Limbs | Fit::Tank => Shape::Open,
            _ => Shape::Full,
        };
    }
    if let Some(k) = westside::canteen_fittings().iter().position(|s| same(b, *s)) {
        // Three tables, and a bench in front of the lockers.
        return if matches!(k, 2 | 3 | 4 | 7) { Shape::Board(0.05) } else { Shape::Full };
    }
    if westside::pumps().iter().any(|s| same(b, *s)) {
        return Shape::Open;
    }
    // The solid parts of what stands in the back rooms are the parts one can see, but for
    // a few that are only an outline.
    let near = |u: &&Unit| (u.at - b.p).flat().len() < 0.6 && b.p.1 > u.at.1 && b.p.1 < u.at.1 + 3.;
    if let Some(unit) = backrooms::UNITS.iter().find(near) {
        match unit.what {
            What::Grow => return Shape::Open,
            What::Potting | What::Worktop => return Shape::Board(0.06),
            _ => {}
        }
    }
    // The laboratories and the archive have a list of their own.
    if let Some(unit) = UNITS.iter().find(|unit| unit.solids().into_iter().any(|part| same(b, unit.span(part)))) {
        return match unit.what {
            Gear::Curtain(_) | Gear::Screen | Gear::Bottles | Gear::Cryo(_) | Gear::Tripod | Gear::Ladder => Shape::Open,
            Gear::Stretcher => Shape::Board(0.12),
            Gear::Workbench | Gear::Preptable | Gear::Netdesk | Gear::Interview | Gear::Listening | Gear::Post => Shape::Board(0.06),
            _ => Shape::Full,
        };
    }
    // A hook on its cable.
    if b.h.1 > 0.9 && b.h.0.max(b.h.2) < 0.11 { Shape::Open } else { Shape::Full }
}
/// Models of ordinary things.
fn prop(b: &Block) -> Shape {
    static THINGS: OnceLock<Vec<(Block, Shape)>> = OnceLock::new();
    let all = THINGS.get_or_init(|| level::level().things.iter().filter(|t| t.item.solid()).map(|t| (t.bounds(), thing(t))).collect());
    all.iter().find(|(o, _)| (o.p - b.p).len() < 0.02).map_or(Shape::Open, |t| t.1)
}
fn thing(t: &Thing) -> Shape {
    use Piece::*;
    // Turned at an angle it fills its box no more.
    let aslant = (2. * t.turn).sin().abs();
    let shape = match t.item {
        Utility | Cabinet | Chest | Drawers | Tallclock | Commode | Bookshelf | Stove | Cooker | Toolchest | Shelves | Rack => Shape::Full,
        Table | Picnic => Shape::Board(0.05),
        Sofa | Armchair | Ottoman | Lounge | Daybed => Shape::Seat(if t.item == Ottoman { 0.95 } else { 0.55 }),
        Car => Shape::Car,
        _ => Shape::Open,
    };
    if aslant > 0.16 { Shape::Open } else { shape }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chest_is_a_box_and_a_table_is_a_board() {
        let g = Game::new();
        let find = |low: V| *g.w.iter().find(|b| b.kind == Kind::Fitting && (b.p - b.h - low).len() < 0.01).unwrap();
        // The chest behind the window of the pawnbroker, and a table of the diner.
        let chest = find(V(9.2, 0., 2.4));
        assert_eq!(parts(&chest), [(chest.p - chest.h, chest.p + chest.h)]);
        let table = parts(&find(V(7.3, 0., 11.35)));
        assert!(table.len() == 1 && table[0].0.1 > 0.6 && table[0].1.1 > 0.7, "{table:?}");
        // What is there never reaches out of its box.
        for b in g.w.iter().filter(|b| b.h.0 > 0.) {
            for (low, high) in parts(b) {
                let out = (low - (b.p - b.h)).0.min((low - (b.p - b.h)).1).min((low - (b.p - b.h)).2);
                let over = ((b.p + b.h) - high).0.min(((b.p + b.h) - high).1).min(((b.p + b.h) - high).2);
                assert!(out > -1e-3 && over > -1e-3 && (high - low).0.min((high - low).1).min((high - low).2) > 0., "{b:?}: {low:?} {high:?}");
            }
        }
    }
}
