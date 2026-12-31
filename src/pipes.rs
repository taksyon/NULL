//! Climbing: pipes, cable bundles, rung ladders and chains.
//!
//! Walk or fall against one while looking at it, holding forward, and the player
//! takes hold. From then on forward climbs where the eyes look: up, or down when
//! looking well down. Back does the opposite. Jump leaps away in the direction of
//! the view, or steps onto a ledge that is within reach when facing it. Crouch lets
//! go. At the upper end the player pulls up onto the surface by themselves, with the
//! same movement as on any ledge.
//!
//! Every place is one line in [`ROUTES`]. A route is not a solid: nothing else in the
//! level has to know about it, guards walk past, and it can hang in front of anything.
//! rungs.rs draws them. The tests climb every one from the foot to the end.
use super::*;
use level::homes::JIB_Z;

/// What it is made of. Only the looks and the sound of it depend on this.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Make {
    Pipe,
    /// Power cables, tied together every half metre.
    Bundle,
    Ladder,
    Chain,
}

/// One thing to climb. It runs straight up from `foot`.
#[derive(Debug)]
pub struct Route {
    pub make: Make,
    /// A point on the wall it is fixed to, at the height where the feet start.
    pub foot: V,
    /// The way the wall faces. The player hangs on this side.
    pub out: V,
    /// Height of the surface at the upper end, or of the railing in front of it.
    pub top: f32,
    /// How far in from the hanging player that surface is stepped on.
    pub step: f32,
    /// Ledges on the way, also by the height that has to be climbed over.
    pub stops: &'static [f32],
}
const fn way(make: Make, foot: V, out: V, top: f32, step: f32, stops: &'static [f32]) -> Route {
    Route { make, foot, out, top, step, stops }
}
const WEST: V = V(-1., 0., 0.);
const NORTH: V = V(0., 0., -1.);
/// Top of the ducts and girders of the undercity.
const HIGH: f32 = UNDER + DECK;

/// Every place, by where it leads.
pub const ROUTES: [Route; 22] = [
    // The approach: straight up the cooling stacks, for those who skip the decks. The
    // first one passes the gallery of the pump works.
    way(Make::Pipe, V(-6.5, 0., 2.7), X, 12., 1., &[5.1]),
    way(Make::Ladder, V(15., 0., -4.), Z, 16., 1., &[]),
    way(Make::Pipe, V(-20.6, 0., 8.6), WEST, 8., 1., &[]),
    way(Make::Bundle, V(-13.5, 8., -14.), WEST, 20., 1., &[]),
    way(Make::Chain, V(13.5, 0., 11.35), X, 4., 1., &[]),
    // The glass front: past the end of every ledge, up to the roof.
    way(Make::Pipe, V(-18., 0., -33.5), WEST, 25.9, 1.3, &[5., 10., 15., 20.]),
    // Behind the tower on the east side, and up the scaffolding.
    way(Make::Bundle, V(18.15, 0., -66.), X, 25.9, 1.6, &[]),
    way(Make::Ladder, V(20.6, 0., -40.), X, 22.5, 0.95, &[2.5, 7.5, 12.5, 17.5]),
    // The arm of the crane, from the back of the market.
    way(Make::Chain, V(21.5, 0., JIB_Z), WEST, 26., 0.95, &[]),
    // Over the sealed gate in the west.
    way(Make::Ladder, V(-30., 0., -51.4), X, 3.5, 0.95, &[]),
    // Lethe House: the front, from the tin roof of the bridge, and the light well.
    way(Make::Pipe, V(43.25, 3.2, -22.5), WEST, 20., 0.78, &[5., 10., 15.]),
    way(Make::Pipe, V(51.8, 0., -18.), NORTH, 21.1, 1.15, &[6.1, 11.1, 16.1]),
    // A water tank on its roof, next to the crane.
    way(Make::Ladder, V(61.4, 20., -37.2), Z, 25.22, 1.4, &[]),
    // Out of the undercity: a chain over the parapet at the deep end of the stairs.
    way(Make::Chain, V(-25.5, UNDER + 0.75, 0.5), Z, 1., 0.95, &[]),
    // The station: the roof of the carriage, and the girder above the platform.
    way(Make::Ladder, V(-22.2, -7.1, -7.), Z, -3.5, 0.95, &[]),
    way(Make::Bundle, V(-26.8, UNDER, -15.), WEST, HIGH, 0.7, &[]),
    // The generator hall: over the rail of the catwalk, and the duct by the switch.
    way(Make::Ladder, V(-15.7, UNDER, -50.4), X, -2.1, 1.3, &[]),
    way(Make::Bundle, V(1.6, UNDER, -38.7), NORTH, HIGH, 0.9, &[]),
    // The store room of the lobby floor: up to the duct through the wall.
    way(Make::Pipe, V(11.9, 0.3, -65.6), WEST, 0.3 + DECK, 0.9, &[]),
    // The pump works: from the street in the north onto the roof above the dock, and
    // from the pipe bridge over the lane onto the settling tanks.
    way(Make::Ladder, V(-17., 0., -17.), NORTH, 8., 1., &[]),
    way(Make::Ladder, V(-12.2, 12., -4.), Z, 16., 1., &[]),
    // The back of the penthouse, for whoever wants to come in through the skylight.
    way(Make::Ladder, V(9.6, 25., -64.15), NORTH, 30., 1., &[]),
];

/// Between the wall and the middle of the pipe.
pub const OFF: f32 = 0.21;
/// Between the wall and the middle of the hanging player.
const HANG: f32 = 0.5;
/// Metres per second, up and down.
const UP: f32 = 2.2;
const DOWN: f32 = 3.0;
/// How much higher than the feet a surface may be to step onto it.
const GRAB: f32 = 1.35;
const LEDGE: f32 = 1.9;
/// Metres between two noises, and how far guards hear them.
const RUNG: f32 = 0.5;
const LOUD: f32 = 2.2;
/// Looking down more than this turns forward into down.
const DOWNWARD: f32 = -0.55;

impl Route {
    /// Where the feet are, hanging at a height.
    pub fn hang(&self, y: f32) -> V {
        V(self.foot.0, y, self.foot.2) + self.out * HANG
    }
    /// Highest place for the feet before stepping off.
    fn end(&self) -> f32 {
        self.top - GRAB
    }
}

data! {
    /// What the player is climbing.
    #[derive(Copy, Default, Debug)]
    struct Climber {
        /// Which of the `ROUTES`.
        on: Option<usize>,
        /// Riding down one of `lines::LINES`: which, how far along, and how fast.
        line: Option<(usize, f32)>,
        pace: f32,
        /// Metres climbed so far, up is positive. Drives the arms and legs.
        climbed: f32,
        /// Metres since the last sound.
        rung: f32,
        /// Seconds until the player may take hold again after letting go.
        pause: f32,
        /// How firmly the hands hold on, 0..1, and the angle from the view to the
        /// wall. Both ease in and out, and only the drawing looks at them.
        grip: f32,
        turn: f32,
        /// How often the player has taken hold, to stop explaining it.
        times: u8,
        /// Left hand, right hand, left foot, right foot (holds.rs), and the route they
        /// are on. They need it a little longer than the player does.
        limbs: [holds::Limb; 4],
        last: usize,
        /// How far the blade is put away to free the right hand, 0..1: first it folds,
        /// then it slips into the sleeve.
        stow: f32,
        /// Seconds since taking hold, how fast the player was before, and seconds of
        /// hanging still.
        caught: f32,
        jolt: V,
        rest: f32,
        /// Which arm carries the weight: -1 the right one, 1 the left one.
        sway: f32,
    }
}

impl Game {
    /// Would the player take hold of this one from where they are?
    fn within_grasp(&self, r: &Route) -> bool {
        let at = r.hang(self.b.p.1);
        let gap = (at - self.b.p).flat();
        let ahead = self.dir().flat().unit();
        let axis = (r.foot + r.out * OFF - self.b.p).flat();
        // Whoever walks past on the ground should not get stuck on it.
        let (near, aimed) = if self.b.ground { (0.3, 0.93) } else { (0.5, 0.75) };
        gap.len() < near
            && ahead.dot(r.out) < -0.4
            && ahead.dot(axis.unit()) > aimed
            && (r.foot.1 - 0.4..r.end() + 0.3).contains(&self.b.p.1)
    }
    /// Take hold of a route.
    fn take_hold(&mut self, id: usize) {
        self.climber.on = Some(id);
        self.climber.last = id;
        self.climber.jolt = self.b.v * (6. / self.b.v.len().max(6.));
        self.climber.rung = 0.;
        self.grab_holds(&ROUTES[id]);
        self.climber.times = self.climber.times.saturating_add(1);
        self.slide = 0.;
        self.sneak = false;
        self.b.v = O;
        self.b.ground = false;
        self.jump_buffer = 0.;
        self.sounds.push(Cue::Rung);
        self.noise.push((self.b.p, LOUD));
        if self.climber.times <= 3 {
            self.say("[FORWARD] CLIMBS WHERE YOU LOOK   /   [JUMP] LEAP OFF   /   [CROUCH] LET GO");
        }
    }
    fn let_go_of_route(&mut self) {
        self.climber.on = None;
        self.climber.pause = 0.35;
    }
    /// Pull up onto the surface `top`, if there is room to stand or crouch.
    fn step_off(&mut self, r: &Route, top: f32, w: &[Block]) -> bool {
        let goal = r.hang(top + 0.01) - r.out * r.step;
        let free = |size| !w.iter().any(|b| b.overlaps(bounds(goal, size)));
        let low = !free(HUMAN);
        // Squeezed in below something: stand up first.
        if low && !free(LOW) || !low && self.crouch {
            return false;
        }
        self.mantle = Some((goal, low));
        self.grab_ledge(goal, r.out * -1., w);
        self.let_go_of_route();
        self.sounds.push(Cue::Mantle);
        true
    }
    /// The ledge that jump would step onto right now.
    pub fn ledge_beside(&self) -> Option<f32> {
        let r = &ROUTES[self.climber.on?];
        let facing = self.dir().flat().unit().dot(r.out) < -0.3;
        let tops = r.stops.iter().chain([&r.top]);
        tops.copied().find(|top| facing && (0.2..LEDGE).contains(&(top - self.b.p.1)))
    }

    /// Is that a ledge on the way, and not the end, which needs no key?
    pub fn beside_a_stop(&self) -> bool {
        let r = self.climber.on.map(|id| &ROUTES[id]);
        r.is_some_and(|r| r.stops.iter().any(|top| self.ledge_beside() == Some(*top)))
    }

    /// Hanging on something, be it a pipe or a rope?
    pub fn holding(&self) -> bool {
        self.climber.on.is_some() || self.climber.line.is_some()
    }

    /// A route under the crosshair, closer than `far`: where a Glitch would hang.
    pub fn reach_route(&self, eye: V, d: V, far: f32) -> Option<V> {
        let mut best: Option<(f32, V)> = None;
        for r in &ROUTES {
            // Where the line of sight passes the pipe, seen from above.
            let axis = (r.foot + r.out * OFF - eye).flat();
            let flat = d.flat();
            if flat.len() < 0.2 {
                continue;
            }
            let t = axis.dot(flat) / flat.dot(flat);
            let q = eye + d * t;
            let miss = (axis - flat * t).len();
            let span = r.foot.1..r.top;
            if t < 1.2 || t > far + 0.25 || miss > 0.16 || !span.contains(&q.1) || d.dot(r.out) > 0. {
                continue;
            }
            let p = r.hang((q.1 - 1.25).clamp(r.foot.1 + 0.02, r.end() - 0.01));
            let me = bounds(p, HUMAN);
            if best.is_none_or(|b| t < b.0) && !self.scene().iter().any(|b| b.overlaps(me)) {
                best = Some((t, p));
            }
        }
        best.map(|b| b.1)
    }
    /// The way out of the wall if a body with its feet at `p` hangs on a route.
    pub fn route_at(p: V) -> Option<V> {
        ROUTES.iter().find(|r| (r.hang(p.1) - p).len() < 0.01 && p.1 < r.end() + 0.01).map(|r| r.out)
    }
    /// Take hold right after a Glitch that ended at a route.
    pub fn catch_route(&mut self) {
        self.climber.on = None;
        self.climber.line = None;
        let here = |r: &Route| (r.hang(self.b.p.1) - self.b.p).len() < 0.01 && self.b.p.1 < r.end() + 0.01;
        let empty = self.carry.is_none() && !self.b.ground;
        if let Some(id) = ROUTES.iter().position(|r| empty && here(r)) {
            self.take_hold(id);
        }
    }

    /// Climb for one step. Returns false while the player isn't holding anything,
    /// and `walk` moves them as usual. Part of `walk`. The two switches: the player is
    /// crouching, and has only just begun to. Beginning to crouch lets go.
    pub fn scale(&mut self, dt: f32, push: i32, jump: bool, (low, drop): (bool, bool), w: &[Block]) -> bool {
        self.climber.pause = (self.climber.pause - dt).max(0.);
        let facing = self.climber.on.and_then(|id| ROUTES.get(id)).map_or(0., |r| {
            // Nobody turns their back to the wall. Beyond this angle only the head turns.
            poise::wrap((-r.out.0).atan2(r.out.2) - self.yaw)
        });
        let facing = self.line_way().map_or(facing, |d| poise::wrap(d.0.atan2(-d.2) - self.yaw));
        let holding = self.holding() as u8 as f32;
        self.climber.grip += (holding - self.climber.grip) * (dt * if holding > 0. { 11. } else { 16. }).min(1.);
        self.climber.turn = poise::wrap(self.climber.turn + poise::wrap(facing - self.climber.turn) * (dt * 12.).min(1.));
        let busy = self.carry.is_some()
            || self.grab.is_some()
            || self.pounce.is_some()
            || self.haul.is_some()
            || self.grapple.pulls()
            || self.mantle.is_some();
        if self.ride_line(dt, busy, jump, (low, drop), w) {
            return true;
        }
        if self.climber.on.is_none() {
            // Looking down at the foot of a ladder is no reason to climb it.
            // Sneaking up to one is fine, the hands stand the player up.
            let low = low && !(self.sneak && self.b.ground);
            let ready = push > 0 && !busy && !low && self.climber.pause <= 0. && self.b.v.1 > -15.;
            let bored = self.b.ground && self.pitch < DOWNWARD;
            let found = ROUTES.iter().position(|r| ready && !bored && self.within_grasp(r));
            match found {
                Some(id) => self.take_hold(id),
                None => return false,
            }
        }
        let Some(r) = self.climber.on.and_then(|id| ROUTES.get(id)) else {
            return false;
        };
        let away = (r.hang(self.b.p.1) - self.b.p).flat();
        if busy || drop || away.len() > 0.9 {
            self.let_go_of_route();
            return false;
        }
        if jump && self.jump_buffer > 0. {
            self.jump_buffer = 0.;
            if let Some(top) = self.ledge_beside() {
                if self.step_off(r, top, w) {
                    return false;
                }
            }
            // Push off with the feet, and go where the eyes look.
            let d = self.dir();
            self.let_go_of_route();
            self.b.v = d.flat().unit() * 4.6 + r.out * 1.6 + Y * (5.2 + 1.8 * d.1);
            // Whoever looks at the wall would go up through the rungs. The feet push off anyway.
            let off = self.b.v.dot(r.out);
            self.b.v = self.b.v + r.out * (2.2 - off).max(0.);
            self.sounds.push(Cue::Rung);
            self.noise.push((self.b.p, LOUD * 1.5));
            return false;
        }

        // Forward goes where the eyes look.
        let way = if self.pitch < DOWNWARD { -push } else { push };
        let end = r.end();
        if way > 0 && self.b.p.1 >= end - 0.005 && self.step_off(r, r.top, w) {
            return false;
        }
        // Hand over hand: faster while an arm pulls, slower while the other reaches.
        let pull = 0.73 + 0.42 * self.pull();
        // After a jump or a fall the arms first have to catch the weight.
        let caught = if self.climber.jolt.1.abs() > 1. { (self.climber.caught - 0.08) / 0.14 } else { 1. };
        let pull = pull * caught.clamp(0., 1.);
        let wish = match way {
            1 => (UP * pull).min((end - self.b.p.1) / dt),
            -1 => -DOWN,
            _ => 0.,
        };
        let rate = (dt * 14.).min(1.);
        let v = self.b.v.1 + (wish - self.b.v.1) * rate;
        let before = self.b.p;
        self.b.v = away * 9. + Y * v.min((end - before.1).max(0.) / dt);
        let size = self.stance();
        sweep(&mut self.b, size, w, dt);
        // Feet on the floor again.
        let landed = self.b.ground;
        if landed && way < 0 || self.b.p.1 < r.foot.1 - 0.5 {
            self.let_go_of_route();
            return true;
        }
        self.b.ground = false;
        let moved = self.b.p.1 - before.1;
        self.climber.climbed += moved;
        self.climber.rung += moved.abs();
        self.hand_over_hand(r, moved / dt, dt);
        if self.climber.rung > RUNG {
            // What the player hears is each hand, see holds.rs. This is for the guards.
            self.climber.rung -= RUNG;
            let quiet = if self.has(Upgrade::SoftStep) { 0.45 } else { 1. };
            self.noise.push((self.b.p, LOUD * quiet));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const W: usize = 26;
    const SPACE: usize = 44;
    const CTRL: usize = 224;

    /// A quiet mission with the player in front of a route, looking at it.
    fn at(id: usize) -> Game {
        let r = &ROUTES[id];
        let mut g = Game::new();
        g.menu = false;
        g.guards.truncate(1);
        g.cams.clear();
        g.b = body(r.hang(r.foot.1 + 0.02) + r.out * 0.25);
        g.yaw = (-r.out.0).atan2(r.out.2);
        g.pitch = 0.2;
        g
    }
    fn hold(g: &mut Game, keys: &[usize], seconds: f32) {
        let mut down = [0; 512];
        keys.iter().for_each(|&k| down[k] = 1);
        for _ in 0..(seconds * 120.) as usize {
            g.hp = 100.;
            g.tick(1. / 120., &down);
        }
    }

    #[test]
    fn every_route_leads_from_its_foot_to_its_end() {
        let mut bad = Vec::new();
        for (id, r) in ROUTES.iter().enumerate() {
            let mut g = at(id);
            let start = bounds(g.b.p, HUMAN);
            if let Some(b) = g.w.iter().find(|b| b.overlaps(start)) {
                bad.push(format!("{id} starts inside {b:?}"));
            }
            hold(&mut g, &[W], 0.4);
            if g.climber.on != Some(id) {
                bad.push(format!("{id} cannot be held"));
            }
            for _ in 0..1800 {
                hold(&mut g, &[W], 0.02);
                if g.climber.on.is_none() && g.mantle.is_none() {
                    break;
                }
            }
            let end = g.b.p;
            hold(&mut g, &[], 1.);
            let inside = (r.hang(0.) - g.b.p).dot(r.out);
            if !g.b.ground || g.b.p.1 < r.top - 1.2 || inside < 0.4 {
                bad.push(format!("{id} ends at {end:?}, then {:?}", g.b.p));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn ledges_on_the_way_can_be_stepped_on() {
        let mut bad = Vec::new();
        for (id, r) in ROUTES.iter().enumerate() {
            for &stop in r.stops {
                let mut g = at(id);
                hold(&mut g, &[W], 0.3);
                for _ in 0..1500 {
                    if g.b.p.1 < stop - 1.2 {
                        hold(&mut g, &[W], 0.02);
                    }
                }
                g.key(SPACE as i32);
                hold(&mut g, &[SPACE], 0.05);
                hold(&mut g, &[], 1.6);
                if !g.b.ground || !(stop - 1.2..stop + 0.1).contains(&g.b.p.1) {
                    bad.push(format!("{id} stop {stop}: {:?}", g.b.p));
                }
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn looking_down_climbs_down_and_the_floor_ends_it() {
        let mut g = at(0);
        hold(&mut g, &[W], 2.);
        let high = g.b.p.1;
        assert!((3.0..4.6).contains(&high), "{high}");
        // Without a key the player just hangs there.
        hold(&mut g, &[], 1.);
        assert!((g.b.p.1 - high).abs() < 0.3 && g.climber.on.is_some());
        g.pitch = -1.;
        hold(&mut g, &[W], 3.);
        assert!(g.climber.on.is_none() && g.b.ground && g.b.p.1.abs() < 0.01);
    }

    #[test]
    fn glitch_takes_hold_of_a_pipe() {
        for id in [1, 5, 11] {
            let r = &ROUTES[id];
            let mut g = at(id);
            // Number 1 is in a lane, so come along the lane.
            let back = if id == 1 { r.out * 1. - X * 4. } else { r.out * 5. };
            g.b.p = r.hang(r.foot.1 + 0.02) + back;
            let d = (r.foot + r.out * OFF + Y * 6. - g.eye()).unit();
            (g.yaw, g.pitch) = (d.0.atan2(-d.2), d.1.asin());
            assert!(g.glitch());
            assert_eq!(g.climber.on, Some(id), "{:?}", g.b.p);
            assert!(g.b.p.1 > r.foot.1 + 3.);
            hold(&mut g, &[W], 0.5);
            assert_eq!(g.climber.on, Some(id));
        }
    }

    #[test]
    fn jump_leaps_away_and_crouch_lets_go() {
        let mut g = at(0);
        hold(&mut g, &[W], 2.);
        let from = g.b.p;
        g.yaw += std::f32::consts::PI;
        g.key(SPACE as i32);
        hold(&mut g, &[SPACE], 0.5);
        assert!(g.climber.on.is_none() && (g.b.p - from).dot(ROUTES[0].out) > 2., "{:?}", g.b.p);
        let mut g = at(0);
        hold(&mut g, &[W], 2.);
        hold(&mut g, &[CTRL], 0.4);
        assert!(g.climber.on.is_none() && g.b.v.1 < -2.);
    }

    #[test]
    fn a_leap_while_looking_at_the_wall_goes_away_from_it() {
        let mut tried = 0;
        for id in 0..ROUTES.len() {
            let r = &ROUTES[id];
            let mut g = at(id);
            hold(&mut g, &[W], 1.5);
            // Only where the hands still hold on, and no ledge is near that jump would step onto.
            if g.climber.on != Some(id) || g.ledge_beside().is_some() {
                continue;
            }
            tried += 1;
            let before = (g.b.p - r.foot).dot(r.out);
            g.key(SPACE as i32);
            hold(&mut g, &[SPACE], 0.02);
            assert!(g.climber.on.is_none() && g.b.v.dot(r.out) > 1.5, "route {id}: {:?}", g.b.v);
            hold(&mut g, &[], 0.1);
            let now = (g.b.p - r.foot).dot(r.out);
            assert!(now >= before - 0.001, "route {id}: {before} to {now}");
        }
        assert!(tried > ROUTES.len() / 2, "only {tried} of {}", ROUTES.len());
    }

    #[test]
    fn sneaking_players_can_climb_and_keep_their_second_jump() {
        // Walking up to it in a crouch.
        let mut g = at(0);
        g.sneak = true;
        hold(&mut g, &[W], 0.6);
        assert!(g.climber.on.is_some() && !g.crouch);
        // Arriving by Glitch in a crouch, with the key switched on or held down.
        for keys in [&[][..], &[CTRL]] {
            let r = &ROUTES[1];
            let mut g = at(1);
            g.sneak = keys.is_empty();
            g.b.p = r.hang(r.foot.1 + 0.02) + r.out * 1. - X * 4.;
            hold(&mut g, keys, 0.3);
            let d = (r.foot + r.out * OFF + Y * 6. - g.eye()).unit();
            (g.yaw, g.pitch) = (d.0.atan2(-d.2), d.1.asin());
            assert!(g.glitch());
            hold(&mut g, keys, 0.5);
            assert_eq!(g.climber.on, Some(1), "{keys:?}");
        }
        // Jumping on with the key held is no reason for a boost, nor is leaping off.
        let mut g = at(0);
        g.owned[Upgrade::AirStep as usize] = true;
        g.key(SPACE as i32);
        hold(&mut g, &[W, SPACE], 1.5);
        assert!(g.climber.on.is_some() && !g.stepped);
        hold(&mut g, &[W], 0.5);
        g.yaw += std::f32::consts::PI;
        g.key(SPACE as i32);
        hold(&mut g, &[SPACE], 0.1);
        assert!(g.climber.on.is_none() && !g.stepped && g.b.v.1 < 5.6, "{:?}", g.b.v);
        g.key(SPACE as i32);
        hold(&mut g, &[SPACE], 0.02);
        assert!(g.stepped);
    }

    #[test]
    fn a_falling_player_can_catch_a_pipe_and_bodies_are_too_heavy() {
        let mut g = at(0);
        g.b.p.1 = 8.;
        g.b.v.1 = -8.;
        hold(&mut g, &[W], 0.1);
        assert!(g.climber.on.is_some() && g.b.p.1 > 6.);
        let mut g = at(0);
        g.carry = Some(0);
        hold(&mut g, &[W], 0.5);
        assert!(g.climber.on.is_none());
    }
}
