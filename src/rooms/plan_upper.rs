//! Traces of people in the bare corners of the upper storeys: what was left by the lifts, in the long corridors and in the ward.
//!
//! The rooms of the laboratories, the archive and the gardens are furnished by their own files.
//! What was left over were the places one only walks through: the ends of the corridors and the
//! small lobbies in front of the lift. Those were clean boxes. A house that takes memories out of
//! people leaves things behind in exactly such places: the cases and shoes of those who came in on
//! their own feet, a bed on wheels that waits for the lift down, sacks of shredded files, and
//! upstairs a wheelchair and a drip for the one member of the board who is kept alive by all this.
//!
//! Everything here stands against a wall and leaves the middle of each way free, so no patrol and
//! no hiding place changes. The two lamps are as dim as the ones the boardroom has.
use super::*;
use crate::clutter::{hang, put, Piece};

const N: f32 = 180.;
const S: f32 = 0.;
const W: f32 = -90.;

/// Two table lamps in the corridor of the gardens, each below a painting: where they shine from.
pub const CONSOLES: [V; 2] = [V(13.0, 21.42, -58.4), V(-13.0, 21.42, -58.4)];

/// The lamps. They belong to the circuit of the storey, so the breaker there puts them out too.
pub fn change(l: &mut Level) {
    for p in CONSOLES {
        l.lamps.push(Lamp {
            p,
            color: 0xffb878,
            reach: 4.2,
            power: 0.36,
            circuit: Circuit::Garden,
            // Only the corridor: the wall behind the lamp is the one of the bar or the boardroom.
            min: V(p.0 - 4., 19.8, -62.),
            max: V(p.0 + 4., 24.7, -58.),
            form: Form::Bulb,
            flicker: 0.,
        });
    }
}

pub fn furnish(l: &mut Level) {
    use Piece::*;
    // --- The laboratories ---
    put(l, FLOOR[2], &[
        // In front of the lift: somebody who goes down and will not come back up, and the washing.
        (Gurney, 14.72, -64.3, S), (Boots, 14.75, -62.8, 150.),
        (WheelMarks, 16.2, -63.6, 30.),
        // The ward: they came with a case each and were told to leave it by the door.
        (Suitcase, 13.5, -64.4, 84.), (SuitcaseB, 12.7, -62.45, 10.), (Boots, 13.3, -63.5, 200.), (Boots, 11.9, -62.4, 120.),
        // The east end of the corridor: the trolley of the last round, left where it ended.
        // A second wheelchair stood here, right beside the one of the room next door, and read as a copy.
        (ServiceCart, 17.15, -58.85, -100.),
    ]);
    hang(l, FLOOR[2], &[(CoatHooks, 13.3, -62.15, 1.7, N), (CoatTan, 13.3, -62.2, 1.14, N)]);
    // --- The archive ---
    put(l, FLOOR[3], &[
        // What the archive does with files nobody may ask for any more.
        (Shred, 11.6, -58.65, N), (Reams, 12.9, -58.5, 20.),
        // And what still comes in, every day: boxes on a truck, not yet signed for.
        (Handtruck, -17.2, -58.7, 160.), (Carton, -16.3, -58.5, 5.), (Carton, -16.3, -58.5, -12.), (Carton, -15.7, -58.45, 30.),
        (Clipboard, -15.7, -58.45, 60.),
    ]);
    hang(l, FLOOR[3], &[(WeKeep, 13.6, -58.12, 1.65, N), (Remembers, -13.6, -58.12, 1.65, N)]);
    // --- The gardens ---
    put(l, FLOOR[4], &[
        // The corridor: a painting, a lamp and something black and expensive, twice.
        (Sideboard, 13.6, -58.4, N), (Decolamp, CONSOLES[0].0, -58.4, 0.), (Blackvases, 14.0, -58.4, 190.),
        (Sideboard, -13.6, -58.4, N), (Decolamp, CONSOLES[1].0, -58.4, 0.), (Books, -14.0, -58.4, 170.),
        // By the lift of the board: one of them does not walk any more, and does not want to die.
        (Wheelchair, 17.2, -63.1, -60.), (DripStand, 17.55, -64.2, 20.),
    ]);
    hang(l, FLOOR[4], &[
        (Pareja, 13.9, -58.14, 1.85, N), (Vanitas, -13.9, -58.14, 1.85, N),
        // Where the staff eat: a coat that has hung there since the summer.
        (CoatHooks, 5.86, -62.85, 1.7, W), (CoatDark, 5.83, -62.85, 1.14, W),
    ]);
    garden::off_the_panels(l, (20., 24.5), [9., 18., -58.5, -57.9]);
    garden::off_the_panels(l, (20., 24.5), [-18., -9., -58.5, -57.9]);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The new things stand at the walls. A guard, who is 0.62 m wide, must still get along the
    /// middle of each corridor and through each lobby as before.
    #[test]
    fn what_was_left_in_the_corridors_leaves_the_way_free() {
        let l = crate::level::level();
        for (y, z) in [(10., -60.), (15., -60.), (20., -60.)] {
            for i in 0..=140 {
                let p = V(-17.5 + i as f32 * 0.25, y + 0.9, z);
                let inside = |b: &Block| (p - b.p).0.abs() < b.h.0 && (p - b.p).1.abs() < b.h.1 && (p - b.p).2.abs() < b.h.2;
                assert!(!l.w.iter().any(|b| b.kind == Kind::Prop && inside(b)), "something stands in the corridor at {p:?}");
            }
        }
        for p in CONSOLES {
            assert!(l.lamps.iter().any(|lamp| lamp.p == p && lamp.power < 0.4), "the lamp at {p:?} is gone or too bright");
        }
    }
}
