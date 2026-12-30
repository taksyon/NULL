//! People on chairs.
//!
//! Whoever has a single post with `Act::Sit` or `Act::Desk` spends the mission on
//! the chair next to it. The post itself is a free spot beside the chair: that is
//! where they get up to when something happens, and where they come back to. In
//! between they glide, because nobody watches the feet of somebody getting up.
//!
//! The body really is in the chair, not just its picture, so a bullet or a hand
//! over the mouth finds it where it seems to be.
use super::*;
use crate::clutter::Piece;

/// How far the seat of each kind of chair is above the floor. A chair that is missing here
/// is never sat on: whoever belongs to it would sit in the air at their post.
fn high(item: Piece) -> Option<f32> {
    Some(match item {
        Piece::Monobloc | Piece::Dining | Piece::Lounge => 0.44,
        Piece::Chair | Piece::Taskchair | Piece::Execchair | Piece::PlainChair => 0.5,
        Piece::ClerkChair | Piece::GuestChair | Piece::CafeChair => 0.48,
        Piece::Boardchair | Piece::Tuftchair => 0.5,
        Piece::Barseat => 0.66,
        Piece::Armchair => 0.54,
        Piece::Sofa => 0.42,
        Piece::ClubSofa => 0.45,
        Piece::Barber | Piece::Wheelchair => 0.6,
        Piece::Barstool => 0.72,
        Piece::CafeStool => 0.6,
        Piece::Stool => 0.8,
        _ => return None,
    })
}
/// Height of the lap in the animation.
const LAP: f32 = 0.47;
/// How far from its post a chair may be.
const REACH: f32 = 1.3;

/// A chair that belongs to somebody.
#[derive(Clone, Copy, Debug)]
pub struct Seat {
    /// The free spot next to it.
    pub post: V,
    /// Where the body is while seated, and which way it looks.
    pub p: V,
    pub face: V,
}
/// Find the chairs for everybody who wants to sit.
pub fn assign(l: &Level) -> Vec<Seat> {
    let posts = l.cast.iter().filter(|s| s.route.len() == 1 && sits(s.route[0].act)).map(|s| s.route[0].p);
    posts
        .filter_map(|post| {
            let far = |t: &&clutter::Thing| (t.p - post).len();
            let chair = l.things.iter().filter(|t| high(t.item).is_some()).min_by(|a, b| far(a).total_cmp(&far(b)))?;
            let face = V(chair.turn.sin(), 0., chair.turn.cos());
            // An armchair is deep: whoever leans back in it would have the cushion in the shins.
            let ahead = if chair.item == Piece::Armchair { 0.17 } else { -0.05 };
            let p = chair.p + Y * (high(chair.item)? - LAP) + face * ahead;
            (far(&chair) < REACH).then_some(Seat { post, p, face })
        })
        .collect()
}
pub fn sits(act: Act) -> bool {
    matches!(act, Act::Sit | Act::Desk)
}

impl Game {
    /// Keep somebody on their chair, or help them out of it. Returns true while
    /// the chair decides where they are, so that nothing else has to.
    pub fn sit(&mut self, i: usize, dt: f32) -> bool {
        let g = &self.guards[i];
        let route = &level().cast[g.spawn].route;
        if route.len() > 1 || !sits(route[0].act) {
            return false;
        }
        let Some(seat) = level().seats.iter().find(|s| s.post == route[0].p) else {
            return false;
        };
        let held = self.carry == Some(i) || self.poise.victim == Some(i);
        let calm = g.up() && g.mind == Mind::Routine && g.stun <= 0. && g.turned <= 0. && !g.freed && !held;
        let before = g.seated;
        let home = before > 0. || (g.b.p - seat.post).len() < 0.45;
        let g = &mut self.guards[i];
        g.seated = if calm && home { (before + dt * 1.5).min(1.) } else { (before - dt * 4.).max(0.) };
        if before.max(g.seated) <= 0. {
            return false;
        }
        let t = g.seated * g.seated * (3. - 2. * g.seated);
        g.b.p = seat.post + (seat.p - seat.post) * t;
        g.b.ground = true;
        if calm {
            g.b.v = O;
            let turn = (dt * 5.).min(1.);
            g.face = (g.face + (seat.face - g.face) * turn + X * 1e-4).unit();
            g.motion.set(route[0].act);
        }
        g.gait.advance(O, g.face, true, false, dt);
        // Whoever gets up has feet already, or they would jump to their place.
        g.motion.tread.suit(g.look, (i % 255) as u8 + 1);
        g.motion.advance(O, g.face, dt);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::run;

    #[test]
    fn everybody_who_sits_has_a_chair_and_can_leave_it() {
        let l = level();
        let sitters: Vec<usize> =
            (0..l.cast.len()).filter(|&i| l.cast[i].route.len() == 1 && sits(l.cast[i].route[0].act)).collect();
        assert!(sitters.len() > 12, "{}", sitters.len());
        let mut g = Game::new();
        g.menu = false;
        for &i in &sitters {
            let post = l.cast[i].route[0].p;
            let seat = l.seats.iter().find(|s| s.post == post);
            let seat = seat.unwrap_or_else(|| panic!("no chair near {post:?}"));
            assert_eq!(l.seats.iter().filter(|s| (s.p - seat.p).len() < 0.3).count(), 1, "shared chair at {post:?}");
            assert_eq!(g.guards[i].b.p, seat.p);
            assert!(sits(g.guards[i].motion.act));
        }
        run(&mut g, 2.);
        for &i in &sitters {
            assert!((g.guards[i].b.p - g.guards[i].home).len() < REACH && sits(g.guards[i].motion.act));
            let at = g.guards[i].b.p;
            g.panic(i, at + X);
        }
        run(&mut g, 1.);
        for &i in &sitters {
            let b = &g.guards[i];
            assert!(b.seated == 0. && !sits(b.motion.act), "still seated at {:?}", b.home);
            let inside = g.w.iter().find(|s| s.overlaps(bounds(b.b.p + Y * 0.02, V(0.25, 0.8, 0.25))));
            assert!(inside.is_none(), "stuck at {:?} in {inside:?}", b.b.p);
        }
    }
}
