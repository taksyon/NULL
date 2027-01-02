//! What people left behind in the lower half of the level: eleven corners that were bare.
//!
//! Every list here answers one question for one place: who was here, and what were they
//! doing when they left? Nothing in it is solid, so cover and routes stay exactly as they
//! were. One lamp is new, behind the tower, where the fire of the camp shone already.
use super::*;
use crate::clutter::{hang, mark, put, Piece::*};
use level::{Form, Lamp, Level};

const S: f32 = 0.;
const E: f32 = 90.;
const N: f32 = 180.;
const W: f32 = -90.;
/// The floors of the undercity, the street, the lobby and the offices.
const UNDER: f32 = -6.;
const LOBBY: f32 = 0.3;
const OFFICES: f32 = 5.;

pub fn furnish(l: &mut Level) {
    street(l);
    under(l);
    lobby(l);
    offices(l);
}

fn street(l: &mut Level) {
    // Behind the market camp somebody answers the posters with paint.
    hang(l, 0., &[(TagKept, 18.9, -64.5, 1.5, E)]);
    put(l, 0., &[(Spray, 19.5, -64.1, 40.)]);
    // The lamp beside it still works: the telephone and the notices are in its light, the answer begins where it ends. It is the
    // only new lamp of this file: cold, against the fire of the camp, which lit this corner before.
    // No guard has a post here. The paint is grey: on a dark wall it is the lighter of the two, on a lit one the darker,
    // and where the light ran out, at the first word, it was neither. So the lamp hangs a little further from the answer.
    l.lamps.push(Lamp {
        p: V(19.32, 3.1, -61.4), color: 0xa8d8e8, reach: 3.8, power: 0.5, circuit: level::Circuit::Street,
        min: V(19., -0.2, -67.2), max: V(23.6, 4.4, -58.2), form: Form::Bulb, flicker: 0.,
    });
    // The east alley by the wreck: the camp is taking the car apart. Two wheels are off and stacked, the tools lie where
    // somebody knelt, the tank has been emptied into a can, and a hand truck waits to take the next load to the fire.
    // The tracks of its wheels lead there. All of it is loose and stops nobody.
    put(l, 0., &[
        (Tyre, 26.2, -51.3, 20.), (Tyre, 26.24, -51.36, 75.), (Tyre, 25.7, -52.5, 0.), (Toolbox, 26.45, -52.7, 30.),
        (Jerrycan, 26.5, -53.7, 100.), (Handtruck, 25.1, -53.5, 200.), (Carton, 24.5, -53.0, 15.), (WheelMarks, 24.4, -55.2, 20.),
    ]);
    // The bare block in the forecourt: a donor sat here with his form until he was called.
    put(l, 0., &[(Forms, 3.5, -27.25, 12.), (Thermos, 4.7, -27.3, 0.), (Suitcase, 5.95, -27.3, 96.)]);
}

fn under(l: &mut Level) {
    // The station, beside the door to maintenance: notices from the year the trains stopped,
    // and a tub under the joint that has dripped ever since.
    hang(l, UNDER, &[(Oldnotices, -28.6, -29.3, 1.5, S), (Missing, -29.6, -29.3, 1.55, S)]);
    put(l, UNDER, &[(Tub, -27.6, -28.75, 14.)]);
    mark(l, UNDER, &[(MarkRings, -27.5, -28.3, 60.), (MarkCrackA, -29.4, -28.2, 8.)]);
    // The generator hall, by the west door: oil is decanted here, and not all of it arrives.
    put(l, UNDER, &[(Jerrycan, -16.7, -39.0, 20.), (Jerrycan, -16.2, -38.7, 75.), (Gallon, -16.75, -39.6, 10.), (Wetfloor, -14.6, -39.4, 200.)]);
    mark(l, UNDER, &[(MarkRings, -15.9, -39.4, 30.), (MarkRings, -15.2, -38.6, 170.), (MarkScuffs, -12.5, -41.6, 90.), (MarkTape, -9.2, -40.2, 4.)]);
    // Its east door: the drums were filled from cans, and the cans were never taken back.
    put(l, UNDER, &[(Jerrycan, 8.9, -52.0, 30.), (Gallon, 9.45, -51.85, 110.), (Canister, 8.3, -52.5, 60.)]);
    mark(l, UNDER, &[(MarkRings, 9.0, -52.4, 0.), (MarkScuffs, 10.6, -53.9, 0.)]);
    // The service lobby: whoever waits for the goods lift has made himself a seat.
    hang(l, UNDER, &[(CoatHooks, 17.6, -58.6, 1.72, W), (CoatTan, 17.6, -58.6, 1.14, W)]);
    put(l, UNDER, &[(Foldchair, 17.0, -59.6, W), (Crate, 17.1, -60.4, 84.), (Thermos, 17.1, -60.35, 0.), (Cassette, 17.0, -60.55, 30.)]);
    mark(l, UNDER, &[(MarkRings, 16.3, -59.9, 100.)]);
}

fn lobby(l: &mut Level) {
    // The locker room: a game between two guards that the shift bell broke off.
    put(l, LOBBY, &[
        (Crate, -2.9, -65.9, 4.), (Chess, -2.9, -65.9, 20.), (Foldchair, -2.9, -65.1, S), (Foldchair, -2.95, -66.75, 170.),
        (Thermos, -3.4, -65.7, 0.),
    ]);
    // The front door: it rains, and nobody takes a wet umbrella past the guard. The second sign
    // stood out in the rain once, where everything is wet anyway; now it warns of what the shoes
    // bring in through the other leaf of the door.
    put(l, LOBBY, &[(Umbrellas, 2.45, -34.6, 20.), (Wetfloor, 2.2, -35.9, 150.), (Wetfloor, -2.7, -35.2, 20.)]);
    // The donors' benches: one of them went up and has not come back for his things.
    put(l, LOBBY, &[(Suitcase, 14.2, -41.2, 84.), (Thermos, 16.4, -42.8, 0.), (Boots, 14.1, -40.3, 200.)]);
    // The back stairs: who sprayed the wall left in a hurry.
    put(l, LOBBY, &[(Spray, -14.4, -64.5, 60.), (Carton, -13.2, -64.3, 8.), (Carton, -13.2, -64.3, -14.), (Tub, -13.1, -63.5, 100.)]);
}

fn offices(l: &mut Level) {
    // The corridor: the desks of those who were let go, on their way to the lift for months.
    put(l, OFFICES, &[
        (ServiceCart, -11.8, -58.95, 86.), (Carton, -11.8, -58.95, 80.), (OfficeTree, -17.3, -58.9, 40.),
        (Handtruck, 15.9, -58.95, 200.), (Carton, 16.7, -58.9, 10.), (Carton, 16.7, -58.9, -20.), (Carton, 16.1, -58.85, 85.),
    ]);
    hang(l, OFFICES, &[(Landscape, -14.3, -58.4, 1.6, N), (MarkGone, 14.6, -58.4, 1.62, N)]);
    // The copier jammed, and what it had eaten lies where it was pulled out.
    put(l, OFFICES, &[(Papers, -6.5, -67.6, 30.), (Papers, -7.3, -68.1, 115.), (Papers, -6.2, -68.3, 70.)]);
    hang(l, OFFICES, &[(PinnedB, -6.4, -69.6, 1.5, S)]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_people_left_behind_is_never_cover_and_never_in_the_way() {
        // The same walls and floors once more, and only these lists on them.
        let mut l = Level { w: level::level().w.clone(), ..Level::default() };
        let solids = l.w.len();
        furnish(&mut l);
        assert_eq!(l.w.len(), solids, "one of the things is solid: guards and bullets would notice");
        assert!(l.things.len() > 40, "{}", l.things.len());
        assert_eq!(l.lamps.len(), 1, "a new lamp changes where one is seen: say so at the top");
        // None of it burns, glows or plays: those belong to the rules.
        assert!(l.things.iter().all(|t| !matches!(t.item, Candles | Radio | Boombox) && t.item.shine().is_none()));
    }
}
