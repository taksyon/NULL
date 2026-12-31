//! People on chairs.
//!
//! Whoever has a single post with `Act::Sit` or `Act::Desk` spends the mission on
//! the chair next to it. On a longer round a chair is one stop among others. The post itself is a free spot beside the chair: that is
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
        Piece::Chair | Piece::Taskchair | Piece::Swivelchair | Piece::Execchair | Piece::PlainChair => 0.5,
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
    let posts = l.cast.iter().flat_map(|s| &s.route).filter(|p| sits(p.act)).map(|p| p.p);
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
    matches!(act, Act::Sit | Act::Desk | Act::Write)
}

impl Game {
    /// Keep somebody on their chair, or help them out of it. Returns true while
    /// the chair decides where they are, so that nothing else has to.
    pub fn sit(&mut self, i: usize, dt: f32) -> bool {
        let g = &self.guards[i];
        let route = &level().cast[g.spawn].route;
        let post = route[g.leg % route.len()];
        // Whoever is about to leave still has the chair of the stop before.
        let to = if g.seated > 0. || route.len() == 1 { None } else { Some(post.p) };
        let theirs = |s: &&Seat| if let Some(p) = to { s.post == p } else { route.iter().any(|r| r.p == s.post) };
        let near = |s: &&Seat| (s.p - g.b.p).len();
        let seat = level().seats.iter().filter(theirs).min_by(|a, b| near(a).total_cmp(&near(b)));
        let Some(seat) = seat.copied().filter(|_| g.seated > 0. || sits(post.act)) else {
            return false;
        };
        if g.seated > 0. && (g.b.p - seat.p).len() > REACH + 0.3 {
            // Somebody has carried them off, and the chair with it.
            self.guards[i].seated = 0.;
            return false;
        }
        let stays = post.p == seat.post;
        let held = self.carry == Some(i) || self.poise.victim == Some(i);
        let easy = g.up() && g.mind == Mind::Routine && g.stun <= 0. && g.turned <= 0. && !g.freed && !held;
        // Whoever dies or faints there sinks off the chair, and lies beside it when the fall is over.
        let limp = !g.up() && !held;
        let calm = stays && easy;
        let before = g.seated;
        let home = before > 0. || (g.b.p - seat.post).len() < 0.45;
        let g = &mut self.guards[i];
        g.seated = if calm && home { (before + dt * 1.5).min(1.) } else { (before - dt * if easy { 1. } else if limp { 1.5 } else { 4. }).max(0.) };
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
            g.motion.set(post.act);
        } else if easy {
            // Nobody jumps up to fetch a book.
            g.b.v = O;
            g.motion.set(Act::Idle);
        }
        g.gait.advance(O, g.face, true, false, dt);
        // Whoever gets up has feet already, or they would jump to their place.
        g.motion.tread.suit(g.look, (i % 255) as u8 + 1);
        g.motion.advance(O, g.face, dt);
        if route.len() > 1 && calm && g.seated >= 1. {
            g.wait -= dt;
            if g.wait <= 0. {
                self.next_post(i);
            }
        }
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

    #[test]
    fn whoever_dies_on_a_chair_sinks_beside_it_and_does_not_dart_away() {
        let l = level();
        let sitters = (0..l.cast.len()).filter(|&i| sits(l.cast[i].route[0].act));
        let mut tried = 0;
        for i in sitters.step_by(5) {
            let mut g = Game::new();
            g.menu = false;
            g.cheats.unseen = true;
            run(&mut g, 0.1);
            g.guards[i].hp = 0;
            let mut last = g.guards[i].b.p;
            for _ in 0..180 {
                run(&mut g, 1. / 120.);
                let now = g.guards[i].b.p;
                assert!((now - last).flat().len() * 120. < 3.2, "{i} darts at {} m/s", (now - last).flat().len() * 120.);
                last = now;
            }
            assert!(g.guards[i].seated == 0., "{i} still sits");
            tried += 1;
        }
        assert!(tried > 2);
    }

    #[test]
    fn the_director_has_an_evening_of_his_own_and_comes_back_to_his_desk() {
        use Act::*;
        let mut g = Game::new();
        g.menu = false;
        g.cheats.unseen = true;
        g.guards.truncate(1);
        let (mut seen, mut stood) = (vec![g.guards[0].motion.act], 0.);
        assert!(g.guards[0].seated == 1. && seen[0] == Write);
        for _ in 0..700 * 4 {
            run(&mut g, 0.25);
            let v = &g.guards[0];
            assert!(v.mind == Mind::Routine && v.up(), "{:?} at {:?}", v.mind, v.b.p);
            stood = if v.b.v.flat().len() < 0.05 { stood + 0.25 } else { 0. };
            assert!(stood < 50., "stands at {:?} for ever, {:?}", v.b.p, v.motion.act);
            if v.motion.act != *seen.last().unwrap() {
                seen.push(v.motion.act);
            }
            if v.seated == 1. && seen.len() > 3 {
                break;
            }
        }
        // Between two things he stands for a moment, turns round, and walks.
        seen.retain(|a| !matches!(a, Walk | Idle));
        seen.dedup();
        assert_eq!(seen, [Write, Browse, Pour, Gaze, Talk, Work, Talk, Write]);
    }
    #[test]
    fn a_start_goes_through_the_director_before_he_runs() {
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        let at = g.guards[0].b.p;
        g.panic(0, at + Z * 4.);
        run(&mut g, 0.45);
        assert!((g.guards[0].b.p - at).flat().len() < REACH && g.guards[0].b.v.flat().len() < 0.3);
        run(&mut g, 2.);
        assert!((g.guards[0].b.p - at).flat().len() > 2., "he is still there");
    }
}
