//! The doors of the two lower storeys: which leaf belongs to which door, the frame it slides in,
//! and the small lamp above it that says who may pass.
//!
//! The leaves are models (tools/shape_doors.py). litter.rs draws them where `leaves` says, and
//! hall.rs draws its own plain ones for all other storeys and wherever the models are missing.
//! The main door and the lift have two sheets for each leaf, as in every real lift: the rear one
//! moves half as fast, so that both of them fit into a wall that is only half as wide as the door.
//! For the rules a door stays what it was, one solid block that slides aside.
//!
//! Measures in here belong to a door: x from its middle to the side it opens to, h from the
//! floor, v out of the wall.
use super::*;
use carpenter::{metal, plain, steel, Bench};
use clutter::Piece;
use fittings::{skin::*, Builder, Paint};
use office_kit::{BLACK, DULL, RUBBER, STEEL};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Look {
    /// The way in from the street: black glass in frames of bronze.
    Front,
    /// Painted steel, for whoever works in the basement of this company.
    Plant,
    /// Veneer, for whoever works at a desk.
    Office,
    Lift,
}

/// Which of them it is, or None for the doors of all other places.
pub fn look(d: &Door) -> Option<Look> {
    let p = d.shut.p;
    if !(-0.1..9.5).contains(&p.1) || p.0.abs() > 18. || !(-70. ..-33.8).contains(&p.2) {
        return None;
    }
    Some(match d.lock {
        Lock::Shaft => Look::Lift,
        _ if p.2 > -34.5 => Look::Front,
        _ if p.1 < 4.7 => Look::Plant,
        _ => Look::Office,
    })
}

/// Are there models for them? Asked once, because the answer lies on the disk.
pub fn models() -> bool {
    static THERE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *THERE.get_or_init(|| looks::vendors() && assets::lists("extra-ground.ncl", "door_plant"))
}

/// Where a door stands on the floor, and the angle at which x points to the side it opens to.
fn stand(d: &Door) -> (V, f32) {
    let way = d.slide.unit();
    (d.shut.p - Y * d.shut.h.1, (-way.2).atan2(way.0))
}

/// The models of a door at this moment: which, where, and how far they are turned (radians).
pub fn leaves(d: &Door) -> impl Iterator<Item = (Piece, V, f32)> {
    use Piece::*;
    let (foot, turn) = stand(d);
    let half = d.slide.unit() * (d.shut.h.0.max(d.shut.h.2) * 0.5);
    // Two doors side by side should not have the same scratches.
    let other = (d.shut.p.0 * 0.143 + d.shut.p.2 * 0.31).floor() as i32 % 2 != 0;
    let pair = |a, b| [Some((a, foot - half + d.slide * d.open, turn)), Some((b, foot + half + d.slide * (d.open * 0.5), turn))];
    let one = |a, b| [Some((if other { b } else { a }, foot + d.slide * d.open, turn)), None];
    let list = match look(d).unwrap_or(Look::Plant) {
        // One of the panes is cracked.
        Look::Front => pair(DoorFront, if d.shut.p.0 > 0. { DoorFrontC } else { DoorFrontB }),
        Look::Lift => pair(DoorLift, DoorLiftB),
        Look::Plant => one(DoorPlant, DoorPlantB),
        Look::Office => one(DoorOffice, DoorOfficeB),
    };
    list.into_iter().flatten()
}

/// How far the wall reaches out from the middle of a door, on the side of `out`. Some of them
/// have stone in front, some do not.
fn depth(l: &Level, d: &Door, out: V) -> f32 {
    let wide = d.shut.h.0.max(d.shut.h.2);
    let beside = d.shut.p - Y * (d.shut.h.1 - 0.4);
    let sides = [d.slide.unit() * (wide + 0.1), d.slide.unit() * (-wide - 0.1)];
    let holds = |t: i32| sides.iter().any(|s| {
        let q = beside + *s + out * (t as f32 * 0.01 - 0.005);
        l.w.iter().any(|w| w.kind != Kind::Door && w.kind != Kind::Prop && w.holds(q))
    });
    (10..24).rev().find(|t| holds(*t)).unwrap_or(10) as f32 * 0.01
}

/// The lamp above a door, seen from `eye`: its middle, and which way it faces.
pub fn lamp(d: &Door, eye: V) -> Option<(V, V)> {
    let look = look(d).filter(|_| models())?;
    let mut out = if d.shut.h.0 > d.shut.h.2 { Z } else { X };
    if (eye - d.shut.p).dot(out) < 0. {
        out = out * -1.;
    }
    let tall = d.shut.h.1 * 2.;
    let foot = d.shut.p - Y * d.shut.h.1;
    // The same sums as in `frame`.
    let v = depth(level(), d, out) + if look == Look::Front { 0.09 } else { 0.022 };
    let h = tall + if look == Look::Front { 0.17 } else { 0.075 };
    Some((foot + Y * h + out * (v + 0.0285), out))
}

/// What shines on a door and changes: the lamp above it, the one on the reader beside it, and
/// the number of the storey above the lift. False if this door has no model.
pub fn lamps(b: &mut Batch, g: &Game, d: &Door, eye: V) -> bool {
    type Known = HashMap<usize, [Option<(V, V)>; 2]>;
    thread_local!(static KNOWN: std::cell::RefCell<Known> = std::cell::RefCell::default());
    if look(d).is_none() || !models() {
        return false;
    }
    let out = if d.shut.h.0 > d.shut.h.2 { Z } else { X };
    let side = (eye - d.shut.p).dot(out) >= 0.;
    let both = || [lamp(d, d.shut.p - out), lamp(d, d.shut.p + out)];
    let Some((mid, out)) = KNOWN.with_borrow_mut(|known| known.entry(d.block).or_insert_with(both)[side as usize]) else { return true };
    let along = d.slide.unit();
    let along = V(along.0.abs(), 0., along.2.abs());
    let powered = g.live(d.circuit);
    // As in `door` in hall.rs.
    let c = match d.lock {
        _ if !powered => 0x2a1712,
        Lock::Free => 0x59ffa0,
        Lock::Staff => if g.card { 0x59ffa0 } else { 0xffb340 },
        Lock::Cell | Lock::Sealed => 0xff3f56,
        Lock::Shaft => 0x67d8ff,
    };
    let mut put = |p: V, size: V, c: u32, on: bool| {
        b.tex(if on { FLARE } else { PLATE }, 1., 0.);
        b.color(c, 1.);
        box_faces(b, p, size);
    };
    if look(d) == Some(Look::Lift) {
        storey_board(g, d, (mid, out), &mut put);
        return true;
    }
    put(mid, along * 0.118 + Y * 0.022 + out.abs() * 0.002, c, powered);
    // The reader stands on the side of the edge that opens.
    let reader = mid - Y * (mid.1 - (d.shut.p.1 - d.shut.h.1) - READER.1 - 0.043) - d.slide.unit() * (d.shut.h.0.max(d.shut.h.2) + READER.0);
    if look(d) != Some(Look::Front) {
        let back = if look(d) == Some(Look::Office) { 0.020 } else { 0.0215 };
        put(reader - out * back, along * 0.030 + Y * 0.006 + out.abs() * 0.002, c, powered);
    }
    true
}

/// Beside the frame at the height of a hand: metres from the opening, and from the floor.
const READER: (f32, f32) = (0.21, 1.14);

/// Where the lift is, in seven strokes of light, and an arrow while it moves.
fn storey_board(g: &Game, d: &Door, (mid, out): (V, V), put: &mut dyn FnMut(V, V, u32, bool)) {
    let near = |i: &&Lift| (g.w[i.block].p - d.shut.p).flat().len() < 4. && !i.auto;
    let Some(lift) = g.lifts.iter().find(near) else { return };
    let on = g.live(lift.circuit);
    let top = g.w[lift.block].top();
    let at = lift.stops.iter().enumerate().min_by(|a, b| (a.1 - top).abs().total_cmp(&(b.1 - top).abs())).map_or(0, |s| s.0);
    let right = V(out.2, 0., -out.0);
    let lit = 0xff8a2c;
    let mut bar = |x: f32, y: f32, w: f32, h: f32, on: bool| {
        put(mid + right * x + Y * y + out * 0.001, right.abs() * w + Y * h + out.abs() * 0.001, if on { lit } else { 0x1c1009 }, on);
    };
    // Which strokes are lit: top, upper right, lower right, bottom, lower left, upper left, middle.
    let strokes = [0b0111111, 0b0000110, 0b1011011, 0b1001111, 0b1100110, 0b1101101u8];
    let number = strokes[at.saturating_sub(1).min(5)];
    let places = [(0., 0.043, true), (0.021, 0.0215, false), (0.021, -0.0215, false), (0., -0.043, true), (-0.021, -0.0215, false), (-0.021, 0.0215, false), (0., 0., true)];
    for (i, (x, y, flat)) in places.into_iter().enumerate() {
        let (w, h) = if flat { (0.032, 0.0075) } else { (0.0075, 0.034) };
        bar(x + 0.045, y, w, h, on && number >> i & 1 == 1);
    }
    // One storey lies below the ground.
    bar(-0.005, 0., 0.026, 0.0075, on && at == 0);
    let gap = lift.stops[lift.goal.min(lift.stops.len() - 1)] - top;
    for (side, moves) in [(1., gap > 0.02), (-1., gap < -0.02)] {
        for (i, w) in [0.034, 0.022, 0.010].into_iter().enumerate() {
            bar(-0.072, side * (0.014 + 0.0105 * i as f32), w, 0.0075, on && moves);
        }
    }
}

const BRONZE: Paint = steel(0x3f3629, 0.62);
const ENAMEL: Paint = metal(0x2c3234, 0.62);

/// The frames of all doors, and what is screwed to the wall beside them.
pub fn build(b: &mut Builder, l: &Level) {
    if !models() {
        return;
    }
    for d in &l.doors {
        let Some(look) = look(d) else { continue };
        let (foot, turn) = stand(d);
        let mut k = Bench::new(b, foot, turn.to_degrees());
        let out = k.way(0., 0., 1.);
        for side in [1., -1.] {
            let deep = depth(l, d, out * side);
            let mut k = k.part(O, if side > 0. { 0. } else { 180. }, 0.);
            frame(&mut k, look, side, (d.shut.h.0.max(d.shut.h.2) * 2., d.shut.h.1 * 2.), deep, d);
        }
        sill(&mut k, look, d.shut.h.0.max(d.shut.h.2) * 2.);
    }
}

/// One side of a frame. `side` is 1 where x runs to the right.
fn frame(k: &mut Bench, look: Look, side: f32, (wide, tall): (f32, f32), deep: f32, d: &Door) {
    let (paint, bar, proud) = match look {
        Look::Front => (BRONZE, 0.15, 0.045),
        Look::Lift => (steel(0x5f6467, 0.5), 0.17, 0.03),
        Look::Plant => (ENAMEL, 0.085, 0.022),
        Look::Office => (metal(0x33302b, 0.7), 0.06, 0.016),
    };
    // From just in front of the leaf to a little in front of the wall.
    let (from, to) = (0.052, deep + proud);
    let (mid, thick) = ((from + to) * 0.5, to - from);
    // The main door has two leaves and one frame around both. Between them stands a post.
    let east = k.way(1., 0., 0.).0;
    let inner = |x: f32| look == Look::Front && (d.shut.p.0 > 0.) == (east * x < 0.);
    for x in [-1., 1.] {
        let bar = if inner(x) { 0.05 } else { bar };
        k.board(V(x * (wide * 0.5 - 0.006 + bar * 0.5), tall * 0.5 + 0.04, mid), V(bar, tall + 0.08, thick), 0.004, paint);
    }
    match look {
        Look::Front => {
            // A box above the doors hides the rails and the motor. One lid has never been closed.
            k.board(V(0., tall + 0.17, (from + deep + 0.09) * 0.5), V(wide + 0.1, 0.34, deep + 0.09 - from), 0.005, BRONZE);
            let x = if inner(1.) { -1. } else { 1. };
            k.board(V(x * (wide * 0.5 + 0.095), tall + 0.17, (from + deep + 0.09) * 0.5), V(0.11, 0.34, deep + 0.09 - from), 0.005, BRONZE);
            k.board(V(0., tall + 0.012, deep + 0.05), V(wide - 0.2, 0.026, 0.05), 0.003, BLACK);
            // Two eyes that look for people.
            k.drum(V(x * -0.35, tall + 0.006, deep + 0.05), V(x * -0.35, tall - 0.034, deep + 0.05), (0.042, 0.022), BLACK, 16);
            k.board(V(0., tall + 0.17, deep + 0.098), V(0.18, 0.058, 0.036), 0.006, BLACK);
            k.b.fine = true;
            for u in [-0.42, 0.42] {
                for h in [0.05, 0.29] {
                    k.drum(V(u * wide, tall + h, deep + 0.09), V(u * wide, tall + h, deep + 0.0925), (0.007, 0.006), DULL, 6);
                }
            }
            k.b.fine = false;
            k.b.busy.push(Block { p: k.at(0., tall + 0.2, deep), h: V(wide * 0.5 + 0.2, 0.3, 0.3), kind: Kind::City });
            return;
        }
        Look::Lift => {
            k.board(V(0., tall + 0.17, mid), V(wide + 0.328, 0.30, thick), 0.004, paint);
            // Black glass, behind which the number of the storey shines.
            k.board(V(0., tall + 0.075 + 0.075, to + 0.004), V(0.30, 0.15, 0.008), 0.003, BLACK);
            return;
        }
        _ => {}
    }
    let head = if look == Look::Plant { 0.15 } else { 0.11 };
    k.board(V(0., tall + head * 0.5 - 0.004, mid + 0.002), V(wide + bar * 2. - 0.01, head, thick + 0.004), 0.004, paint);
    // The lamp sits in a shell of its own.
    k.board(V(0., tall + 0.075, to + 0.012), V(0.166, 0.054, 0.028), 0.007, BLACK);
    let x = -side * (wide * 0.5 + READER.0);
    reader(k, V(x, READER.1, deep), d.lock != Lock::Free);
    let p = k.at(x, READER.1, deep);
    k.b.busy.push(Block { p, h: V(0.14, 0.2, 0.14), kind: Kind::City });
    k.b.fine = true;
    if look == Look::Plant {
        // Screws, and rubber where the leaf arrives.
        for h in [0.2, 0.95, 1.7, 2.4] {
            for x in [-1., 1.] {
                let u = x * (wide * 0.5 + bar * 0.55);
                k.drum(V(u, h, to), V(u, h, to + 0.0025), (0.007, 0.006), DULL, 6);
            }
        }
    }
    k.b.fine = false;
}

/// For a card, or a plate to push where everybody may pass.
fn reader(k: &mut Bench, at: V, card: bool) {
    k.board(at + Z * 0.004, V(0.088, 0.148, 0.008), 0.003, DULL);
    k.board(at + Z * 0.017, V(0.074, 0.134, 0.022), 0.009, plain(0x17191b, 0.55));
    k.b.fine = true;
    if card {
        // A slot, bright from ten thousand cards.
        k.board(at + V(0., -0.018, 0.0285), V(0.050, 0.050, 0.003), 0.004, plain(0x26292c, 0.4));
        k.board(at + V(0., -0.050, 0.029), V(0.056, 0.005, 0.003), 0., steel(0x8b8f91, 0.4));
    } else {
        k.drum(at + V(0., -0.018, 0.027), at + V(0., -0.018, 0.034), (0.026, 0.023), STEEL, 20);
    }
    k.b.fine = false;
}

/// The floor in the opening: steel, with the slot that the leaf runs in.
fn sill(k: &mut Bench, look: Look, wide: f32) {
    let deep = match look { Look::Front => 0.42, Look::Lift => 0.26, _ => 0.20 };
    let paint = if look == Look::Office { steel(0x5a5449, 0.6) } else { DULL };
    k.board(V(0., 0.0025, 0.), V(wide, 0.005, deep), 0., paint);
    let slots: &[f32] = if matches!(look, Look::Front | Look::Lift) { &[-0.021, 0.021] } else { &[0.] };
    for v in slots {
        k.board(V(0., 0.0031, *v), V(wide, 0.005, 0.020), 0., RUBBER);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The part of an opening that a door covers, measured along its wall.
    fn covered(d: &Door) -> (f32, f32) {
        let along = d.slide.unit();
        let half = |piece: Piece| piece.size().0 * 0.5;
        let spans: Vec<_> = leaves(d).map(|(piece, p, _)| ((p - d.shut.p).dot(along) - half(piece), (p - d.shut.p).dot(along) + half(piece))).collect();
        (spans.iter().map(|s| s.0).fold(9., f32::min), spans.iter().map(|s| s.1).fold(-9., f32::max))
    }

    #[test]
    fn what_one_sees_of_a_door_is_as_far_open_as_what_one_runs_into() {
        let l = level();
        let mut seen = 0;
        for d in l.doors.iter().filter(|d| look(d).is_some()) {
            seen += 1;
            let wide = d.shut.h.0.max(d.shut.h.2);
            for open in [0., 0.3, 0.7, 1.] {
                let d = Door { open, ..d.clone() };
                let (from, _) = covered(&d);
                let edge = d.slide.len() * open - wide;
                assert!((from - edge).abs() < 0.03, "{:?} {open}: {from} {edge}", d.shut.p);
            }
            // While it is shut nobody looks past it on the other side either.
            assert!(covered(d).1 > wide - 0.02, "{:?}", d.shut.p);
        }
        assert_eq!(seen, 15);
    }

    #[test]
    fn the_main_door_parts_in_the_middle_and_stays_within_its_wall() {
        let l = level();
        let doors: Vec<_> = l.doors.iter().filter(|d| look(d) == Some(Look::Front)).collect();
        assert_eq!(doors.len(), 2);
        for d in doors {
            assert!(d.slide.0 * d.shut.p.0 > 0., "{:?} slides {:?}", d.shut.p, d.slide);
            let open = Door { open: 1., ..d.clone() };
            // The windows beside it begin 3.3 metres from the middle.
            let far = d.shut.p.0.abs() + covered(&open).1;
            assert!(far < 3.3, "{far}");
        }
    }
}
