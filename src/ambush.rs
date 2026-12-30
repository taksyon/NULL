//! Films of the assassinations from behind, through the player's eyes and from outside.
//! Part of portrait.rs.
//!
//! Every shot starts just before the key is pressed: `dev/film slay-hush 0.04 24`. Names:
//! slay, the way, who it is unless it is a guard, and from where one looks unless it is
//! through the player's eyes.
use super::*;
use crate::assassin::Way;

/// Somebody stands 1.25 m ahead, looks the other way and is about to regret it.
fn stand(s: &mut Scenery, look: Look, role: Role) {
    s.g.menace = 8.;
    s.g.poise.armed = 1.;
    s.guard(1.25);
    (s.g.guards[1].look, s.g.guards[1].role) = (look, role);
    s.g.guards[1].wait = 99.;
    s.anchor = Some((s.g.b.p - Z, Z * -1.));
    s.hold(&[], 0.5);
}
/// Somebody sits on a chair of their own somewhere in the level, with the player behind.
fn sit(s: &mut Scenery, look: Look) {
    s.g.menace = 8.;
    s.g.poise.armed = 1.;
    let l = level();
    let sitter = |c: &crate::level::Spawn| c.look == look && c.route.len() == 1 && crate::seats::sits(c.route[0].act);
    let k = l.cast.iter().position(sitter).expect("nobody like that sits anywhere");
    let seat = l.seats.iter().find(|q| q.post == l.cast[k].route[0].p).unwrap();
    let g = &mut s.g.guards[1];
    (g.spawn, g.look, g.role, g.seated) = (k, look, l.cast[k].role, 1.);
    (g.b.p, g.face, g.home) = (seat.p, seat.face, seat.post);
    s.g.b.p = V(seat.p.0, seat.post.1, seat.p.2) - seat.face * 1.3;
    s.g.yaw = seat.face.0.atan2(-seat.face.2);
    s.anchor = Some((V(seat.p.0, seat.post.1, seat.p.2) - seat.face * 0.3, seat.face));
    s.hold(&[], 0.5);
}
fn person(s: &mut Scenery) {
    stand(s, Look::Guard, Role::Guard);
}
/// For somebody who wants a calm picture: HEAD MOVEMENT 0. The name of the shot does the rest.
fn calmly(s: &mut Scenery) {
    person(s);
    s.g.nodding = 0.;
}
/// The two go to the staff lockers, beside the glass over the washing trough.
fn indoors(s: &mut Scenery) {
    let g = &mut s.g;
    (g.b.p, g.yaw) = (V(3.4, 0.31, -65.1), 0.35);
    let ahead = V(g.yaw.sin(), 0., -g.yaw.cos());
    let spot = g.b.p + ahead * 1.25;
    (g.guards[1].b.p, g.guards[1].home, g.guards[1].face, g.guards[1].wait) = (spot, spot, ahead, 99.);
    s.anchor = Some((g.b.p + ahead, ahead));
    s.hold(&[], 0.3);
}
/// What the glass shows has to be the same scene, and from the front. The thrust turns the
/// view to the right, and there it hangs.
fn washing(s: &mut Scenery) {
    person(s);
    indoors(s);
}
fn man(s: &mut Scenery) {
    stand(s, Look::Civilian(0), Role::Civilian);
}
/// Somebody who stands at their own place in the dry and reads on a telephone. They have it
/// in the hand to the end. Who does that depends on their number in the city.
fn reader(s: &mut Scenery) {
    const TIME: f32 = 6.;
    let before = s.g.clone();
    let owns = |look: Look| matches!(look, Look::Civilian(_) | Look::Executive(_));
    let alone = |c: &crate::level::Spawn| owns(c.look) && c.role == Role::Civilian && c.route.len() == 1 && c.route[0].act == Act::Idle;
    for (k, c) in level().cast.iter().enumerate().filter(|(k, c)| *k > 1 && *k < 200 && alone(c)) {
        let (spot, ahead) = (c.route[0].p, c.route[0].face.flat().unit());
        if before.drenched(spot + Y) || actor::a_caller(c.look, k as u8 + 1, TIME) != k as u8 + 1 {
            continue;
        }
        s.g = before.clone();
        let g = &mut s.g;
        (g.menace, g.poise.armed) = (8., 1.);
        let mut other = g.guards[1].clone();
        other.b.p = SPOT + X * -60.;
        g.guards.resize(k + 1, other);
        let b = &mut g.guards[k];
        (b.spawn, b.look, b.role, b.home, b.b.p, b.face) = (k, c.look, c.role, spot, spot, ahead);
        (b.wait, b.leg) = (99., 0);
        b.motion = Default::default();
        (g.b.p, g.yaw) = (spot - ahead * 1.25, ahead.0.atan2(-ahead.2));
        s.anchor = Some((spot - ahead * 0.25, ahead));
        s.hold(&[], 0.5);
        let m = &mut s.g.guards[k].motion;
        (m.act, m.time, m.life.mood) = (Act::Idle, TIME, [0; 2]);
        if s.g.clone().assassinate_by(Way::Hush) {
            return;
        }
    }
}
fn woman(s: &mut Scenery) {
    stand(s, Look::Executive(1), Role::Civilian);
}
fn heavy(s: &mut Scenery) {
    stand(s, Look::Enforcer, Role::Enforcer);
}
fn sitting_man(s: &mut Scenery) {
    sit(s, Look::Civilian(5));
}
fn sitting_woman(s: &mut Scenery) {
    sit(s, Look::Executive(1));
}
/// The key is pressed.
fn press<const WAY: usize>(s: &mut Scenery) {
    let way = [Way::Hush, Way::Through, Way::Kneel, Way::Rim, Way::Chin, Way::Seat][WAY];
    if way == Way::Chin {
        // Looks this way and sees nothing.
        s.g.guards[1].face = s.g.dir().flat().unit() * -1.;
        s.g.guards[1].alert = 0.;
    }
    if !s.g.assassinate_by(way) {
        eprintln!("no room for {way:?}");
    }
}

/// The same people at the same moment when nobody presses the key. With NULL_COST=1 a film
/// compares the two, and that is what an assassination costs.
pub(super) fn idle(shot: &Shot, calm: &Game, scene: &Scene, seconds: f32) -> Option<Game> {
    if !shot.name.starts_with("slay") {
        return None;
    }
    let mut targets = Targets::default();
    let mut set = Scenery { g: calm.clone(), scene, targets: &mut targets, before: None, down: Vec::new(), honest: false, mash: None, then: Vec::new(), anchor: None };
    (shot.play)(&mut set);
    set.then.clear();
    set.hold(&[], seconds);
    (set.g.cloak, set.g.timer) = (0., 0.);
    Some(set.g)
}

pub(super) fn shots() -> Vec<Shot> {
    let eyes = |name, play| Shot { name, camera: None, fov: 74., play };
    let side = |name, play| Shot { name, camera: Some(from(-75., 2.6, 1.35, 1.0)), fov: 42., play };
    let front = |name, play| Shot { name, camera: Some(from(28., 2.7, 1.45, 1.0)), fov: 42., play };
    let mut all = Vec::new();
    macro_rules! film {
        ($way:literal: $($who:ident $eyes:literal $side:literal $front:literal),* $(,)?) => {$(
            let play: fn(&mut Scenery) = |s| {
                $who(s);
                s.then = vec![(0.02, press::<$way>)];
            };
            all.extend([eyes($eyes, play), side($side, play), front($front, play)]);
        )*};
    }
    film!(0: person "slay-hush" "slay-hush-side" "slay-hush-front",
        calmly "slay-hush-calm" "slay-hush-calm-side" "slay-hush-calm-front",
        person "slay-hush-bloodless" "slay-hush-bloodless-side" "slay-hush-bloodless-front",
        man "slay-hush-man" "slay-hush-man-side" "slay-hush-man-front",
        reader "slay-hush-reader" "slay-hush-reader-side" "slay-hush-reader-front",
        woman "slay-hush-woman" "slay-hush-woman-side" "slay-hush-woman-front");
    film!(1: person "slay-through" "slay-through-side" "slay-through-front",
        washing "slay-through-mirror" "slay-through-mirror-side" "slay-through-mirror-front",
        calmly "slay-through-calm" "slay-through-calm-side" "slay-through-calm-front",
        man "slay-through-man" "slay-through-man-side" "slay-through-man-front",
        woman "slay-through-woman" "slay-through-woman-side" "slay-through-woman-front");
    film!(2: person "slay-kneel" "slay-kneel-side" "slay-kneel-front",
        heavy "slay-kneel-heavy" "slay-kneel-heavy-side" "slay-kneel-heavy-front",
        man "slay-kneel-man" "slay-kneel-man-side" "slay-kneel-man-front",
        woman "slay-kneel-woman" "slay-kneel-woman-side" "slay-kneel-woman-front");
    film!(3: heavy "slay-rim" "slay-rim-side" "slay-rim-front");
    film!(4: person "slay-chin" "slay-chin-side" "slay-chin-front",
        man "slay-chin-man" "slay-chin-man-side" "slay-chin-man-front",
        woman "slay-chin-woman" "slay-chin-woman-side" "slay-chin-woman-front");
    film!(5: sitting_man "slay-seat" "slay-seat-side" "slay-seat-front",
        sitting_woman "slay-seat-woman" "slay-seat-woman-side" "slay-seat-woman-front");
    all
}
