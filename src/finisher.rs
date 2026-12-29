//! What a drop assassination looks like: a short scene played on top of the rules.
//!
//! pounce.rs decides who dies, what is heard and what is said, all at the moment of
//! impact. From then on this file is the director. For about a second and a half it
//! moves three things:
//!
//! * the player's body and eyes: down onto the shoulders, along with the fall, and
//!   up again ([`Game::eye`] asks here first);
//! * the victim: which way they face and how far their collapse has come;
//! * time: around the cut the rest of the world runs at a quarter of its speed.
//!
//! The hands are not placed here. clinch.rs reaches for the victim's real collar
//! when the picture is drawn, and uses [`Game::clasp`] and the times below.
//!
//! The scene never decides anything. If the player walks or strikes towards the
//! end, it hands back control at once and fades out.
use super::*;
use crate::motion::Act;

data! {
    /// Which scene is played.
    enum Blow {
        /// The blade goes in beside the neck.
        Blade,
        /// Arms around the throat until they sleep.
        Choke,
        /// Heavy armour: the blade slips off and the player jumps clear.
        Glance,
    }
}
data! {
    #[derive(Copy)]
    struct Finish {
        victim: usize,
        /// Somebody standing next to them, who gets a spike from the launcher.
        second: Option<usize>,
        blow: Blow,
        /// Seconds since the impact.
        t: f32,
        /// How hard the landing on them was, 0..1.
        hard: f32,
        /// They looked at the player, so they fall on their back.
        front: bool,
        /// Horizontal direction the victim falls, which is where the player looks.
        ahead: V,
        /// The victim's feet, and their neck right now.
        spot: V,
        neck: V,
        /// Where the eyes and the view were at the impact.
        eye0: V,
        yaw0: f32,
        pitch0: f32,
        /// How fast eyes and view were moving, so that the scene goes on from there: m/s,
        /// and radians per second (yaw, pitch).
        rush: V,
        turning: V,
        /// Where the scene looked in the step before, how fast that was turning, and how
        /// far the view still has to come up when the player has it back.
        gaze: V,
        coast: V,
        lift: f32,
        /// Seconds until the eyes have arrived.
        arrive: f32,
        /// How high above the victim's feet the boots met them, and how far hands and
        /// blade were raised already.
        perch: f32,
        ready: f32,
        /// Where the eyes are now, and how much that counts (1 all, 0 not at all).
        eye: V,
        weight: f32,
        /// The player has control again and the scene is fading out.
        over: bool,
    }
}

/// Seconds after the impact when the blade is in, and when it starts to come out.
pub const IN: f32 = 0.17;
pub const OUT: f32 = 1.02;
/// The world is slow until here.
const SLOW: f32 = 0.30;
/// From here on moving or striking ends the scene.
const CANCEL: f32 = 0.92;
/// Seconds the last part takes, when the player's own eyes take over again.
const FADE: f32 = 0.40;
/// When the spike for a second victim is fired.
pub const SPIKE: f32 = 0.42;
/// Seconds in which the eyes come to rest above the shoulder, at least and at most.
const ARRIVE: (f32, f32) = (0.16, 0.25);
/// Height of the shoulders the player crouches on.
pub const PERCH: f32 = 1.33;
/// How far apart two victims may stand.
const PAIR: f32 = 1.4;
/// Height and forward distance of the neck during the two falls, every tenth of a
/// second: measured from the clips, see the test in clinch.rs.
pub const NECK: [[(f32, f32); 12]; 2] = [
    [(1.45, -0.01), (1.40, -0.08), (1.39, -0.08), (1.39, -0.05), (1.37, 0.03), (1.21, 0.15),
     (1.15, 0.21), (1.10, 0.31), (0.94, 0.47), (0.74, 0.59), (0.44, 0.68), (0.22, 0.71)],
    [(1.45, 0.01), (1.39, 0.19), (1.36, 0.23), (1.34, 0.26), (1.28, 0.35), (1.12, 0.48),
     (0.78, 0.63), (0.65, 0.67), (0.44, 0.69), (0.16, 0.65), (0.16, 0.65), (0.16, 0.65)],
];

/// A number that looks random, 0..1.
fn rand(i: u32) -> f32 {
    ((i % 9973) as f32 * 73.273).sin().mul_add(3571.13, 0.).fract().abs()
}
fn soft(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}


impl Finish {
    /// Seconds after the impact when both reach the floor.
    pub fn down(&self) -> f32 {
        if self.blow == Blow::Choke { 1.05 } else { 0.74 }
    }
    /// When the scene ends by itself.
    fn end(&self) -> f32 {
        match self.blow {
            Blow::Blade => 1.32,
            Blow::Choke => 1.55,
            Blow::Glance => 0.40,
        }
    }
    /// How far the clip of the collapse has come. The knees give way first, then
    /// everything goes at once.
    fn collapse(&self) -> f32 {
        let long = if self.front { 0.9 } else { 1.1 };
        let buckle = 0.16 * soft(self.t / 0.3);
        let fall = ((self.t - 0.24) / (self.down() - 0.24)).clamp(0., 1.);
        buckle + (long - 0.16) * fall.powf(0.85) + (self.t - self.down()).max(0.)
    }
    /// The neck, `clip` seconds into the collapse.
    fn neck_at(&self, clip: f32) -> V {
        let path = &NECK[self.front as usize];
        let at = (clip * 10.).clamp(0., 11.);
        let i = (at as usize).min(10);
        let (a, b, k) = (path[i], path[i + 1], at - i as f32);
        self.spot + Y * (a.0 + (b.0 - a.0) * k) + self.ahead * (a.1 + (b.1 - a.1) * k)
    }
    /// The same without the small jerks of a collapsing body. The eyes follow this one.
    fn neck_calm(&self) -> V {
        let now = self.collapse();
        (-3..=3).fold(O, |sum, k| sum + self.neck_at(now + k as f32 * 0.045) * (1. / 7.))
    }
    /// The path of something that still has its old speed at first and rests at the end:
    /// how many seconds of that speed to add.
    fn glide(&self) -> f32 {
        let s = (self.t / self.arrive).clamp(0., 1.);
        self.arrive * s * (1. - s) * (1. - s)
    }
    /// Right of the direction the victim falls.
    pub fn right(&self) -> V {
        V(-self.ahead.2, 0., self.ahead.0)
    }
}

impl Game {
    /// True while the scene has the player's body in its hands.
    pub fn staged(&self) -> bool {
        self.finish.is_some_and(|f| !f.over)
    }
    /// The eyes during the scene, blended with where they would be otherwise.
    pub fn staged_eye(&self, usual: V) -> V {
        self.finish.map_or(usual, |f| usual + (f.eye - usual) * soft(f.weight))
    }
    /// How much the arms belong to the scene, 0..1. They are raised during the fall.
    pub fn clasp(&self) -> f32 {
        // Whoever cuts right before the landing still has both arms down. They are swept
        // along within a few pictures. Without that they would be up there all at once.
        let swept = self.slicing() * soft(self.plunge.cut / 0.10);
        let raised = 1. - (1. - soft(self.poise.dive)) * (1. - swept);
        match self.finish {
            Some(f) => ((f.ready + (1. - f.ready) * soft(f.t / 0.12)) * soft(f.weight)).max(if f.over { raised } else { 0. }),
            // Around an ankle on the edge above, until they are past.
            _ => self.haul.map_or(raised, |h| soft(h.2 / 0.08) * (1. - soft((h.2 - 0.22) / 0.2))),
        }
    }
    /// Bare hands during the quiet version.
    pub fn blade_out(&self) -> bool {
        match (self.finish, self.pounce) {
            (Some(f), _) if !f.over => f.blow != Blow::Choke,
            (_, Some(p)) => p.1,
            (Some(f), _) if self.plunge.armed.is_none() => f.blow != Blow::Choke,
            _ => self.plunge.armed != Some(false),
        }
    }
    /// Who the hands reach for.
    pub fn clasped(&self) -> Option<usize> {
        self.finish.map(|f| f.victim).or(self.pounce.map(|p| p.0)).or(self.haul.map(|h| h.0))
    }
    /// How fast everything runs because of the scene. A held breath around the cut.
    pub fn breath(&self) -> f32 {
        match self.finish {
            Some(f) if f.t < SLOW && !f.over => 0.25,
            // Back to normal over a moment, not with a jerk.
            Some(f) if !f.over => 0.25 + 0.75 * soft((f.t - SLOW) / 0.15),
            // It is drawn in right before the impact.
            _ => 1. - 0.6 * self.hush(),
        }
    }

    /// Turn the view softly towards the neck of whoever the player leaps at.
    pub fn lock_on(&mut self, i: usize, dt: f32) {
        let to = self.guards[i].b.p + Y * 1.42 - self.eye();
        // Somebody falling past at arm's length is quick to lose sight of.
        let Some(h) = self.haul else {
            // From a leap the view arrives where the scene begins: the neck ahead and
            // below, not straight under the chin.
            let k = (dt * (self.leap * 46.).min(13.)).min(1.);
            let to = to + self.dir().flat().unit() * 0.26;
            return self.turn_to(to, k, k);
        };
        let k = (dt * (3. + 14. * (0.2 + h.2 * 1.6))).min(1.);
        self.turn_to(to, k, k);
    }
    /// Turn the view part of the way towards a direction.
    fn turn_to(&mut self, to: V, yaw: f32, pitch: f32) {
        // From behind one wants to see both people, not the tops of their heads.
        let lowest = if self.third { -0.74 } else { -1.35 };
        if to.flat().len() > 0.12 {
            self.yaw += poise::wrap(to.0.atan2(-to.2) - self.yaw) * yaw;
        }
        self.pitch += (to.unit().1.asin().clamp(lowest, 1.2) - self.pitch) * pitch;
    }

    /// Somebody else close enough to die in the same moment.
    pub fn neighbour(&self, i: usize) -> Option<usize> {
        let at = self.guards[i].b.p;
        (0..self.guards.len())
            .filter(|&j| j != i)
            .filter(|&j| {
                let g = &self.guards[j];
                let plated = matches!(g.role, Role::Enforcer | Role::Warden) && !self.has(Upgrade::Terminal);
                g.up() && g.hostile() && !g.machine() && !plated
                    && !matches!(g.role, Role::Hunter | Role::Protector)
                    && (g.b.p - at).len() < PAIR
                    && clear(&self.w, at + Y * 1.3, g.b.p + Y * 1.3)
            })
            .min_by(|&a, &b| {
                let far = |j: usize| (self.guards[j].b.p - at).len();
                far(a).total_cmp(&far(b))
            })
    }

    /// Begin the scene. Called at the moment of impact, before the rules put the
    /// victim down.
    pub fn stage(&mut self, i: usize, blow: Blow, second: Option<usize>) {
        let (eye, spot, face) = (self.eye(), self.guards[i].b.p, self.guards[i].face.flat().unit());
        let toward = (spot - self.b.p).flat();
        let view = self.dir().flat().unit();
        // Mostly the way the player looks, a little the way they flew.
        let wish = (view + toward * 0.6).unit();
        let ahead = self.free_way(spot, wish);
        let fall = (-self.b.v.1).max(0.);
        let ready = self.clasp();
        // After a leap the view was turning already.
        let turning = if self.b.ground || self.haul.is_some() { O } else { self.plunge.turning };
        self.finish = Some(Finish {
            victim: i,
            second,
            blow,
            t: 0.,
            hard: if self.b.ground { 0. } else { (fall / 17.).clamp(0.3, 1.) },
            front: face.dot(ahead) < 0.,
            ahead,
            spot,
            neck: spot + Y * 1.45,
            eye0: eye,
            yaw0: self.yaw,
            pitch0: self.pitch,
            rush: if self.b.ground { O } else { self.b.v * (18. / self.b.v.len().max(18.)) },
            turning,
            gaze: V(self.yaw, self.pitch, 0.),
            coast: O,
            lift: 0.,
            // A slow fall takes longer to come to rest. Nobody speeds up in an impact.
            arrive: (1.9 * (eye.1 - spot.1 - 2.1).max(0.) / fall.max(1.)).clamp(ARRIVE.0, ARRIVE.1),
            perch: (self.b.p.1 - spot.1).clamp(0., PERCH),
            ready,
            eye,
            weight: 1.,
            over: false,
        });
        self.b.v = O;
        self.lean = 0.;
        self.aim = false;
        self.block = false;
    }
    /// The direction closest to `wish` in which a body has room to fall.
    fn free_way(&self, at: V, wish: V) -> V {
        let right = V(-wish.2, 0., wish.0);
        let ways = [0f32, 0.6, -0.6, 1.2, -1.2, 1.9, -1.9, 2.6, -2.6];
        ways.into_iter()
            .map(|a| wish * a.cos() + right * a.sin())
            .find(|&d| {
                let end = at + d * 1.15;
                clear(&self.w, at + Y * 0.6, end + Y * 0.6)
                    && clear(&self.w, at + Y * 1.5, end + Y * 1.5)
                    && !clear(&self.w, end + Y * 0.6, end - Y * 0.5)
            })
            .unwrap_or(wish)
    }

    /// Steer the player's body through the scene. Runs just before it moves.
    pub fn ride(&mut self, dt: f32) {
        let Some(f) = self.finish.filter(|f| !f.over) else { return };
        // On the shoulders first, then astride the body on the floor.
        let sink = soft((f.t - 0.2) / (f.down() - 0.2));
        let stand = f.spot + f.ahead * (-0.16 + 0.24 * sink);
        let shoulder = (f.neck.1 - f.spot.1 - 0.12).min(f.perch);
        let height = if f.blow == Blow::Glance { shoulder } else { shoulder * (1. - sink) };
        let goal = stand + Y * height;
        let to = goal - self.b.p;
        let pace = (to.len() / dt).min(8.);
        // The physics add gravity, so take it out beforehand.
        self.b.v = to.unit() * pace + Y * (22. * dt);
        if sink >= 1. {
            // Let the floor carry them again.
            self.b.v.1 = -1.;
        }
    }

    /// Everything else, once per step after the characters have moved. `dt` is the
    /// player's own time.
    pub fn finishing(&mut self, dt: f32) {
        let Some(mut f) = self.finish else { return };
        let before = f.t;
        f.t += dt;
        let passed = |at: f32| before < at && f.t >= at;
        let i = f.victim;
        if f.blow != Blow::Glance {
            // The victim turns with the weight on them and goes down.
            let g = &mut self.guards[i];
            let face = f.ahead * if f.front { -1. } else { 1. };
            g.face = (g.face + (face - g.face) * (dt * 16.).min(1.)).unit();
            g.motion.supine = if f.front { 1 } else { -1 };
            if g.motion.act == Act::Fall && !f.over {
                g.motion.time = f.collapse();
            }
            if g.b.ground {
                g.b.v = O;
            }
            // From high up there is too much speed left to stop at once: both slide.
            let skid = (f.hard - 0.6).max(0.) * 4.5 * soft((f.t - f.down() + 0.12) / 0.1) * (1. - soft((f.t - f.down()) / 0.35));
            let step = f.ahead * (skid * dt);
            let ahead = f.neck_at(f.collapse()) + f.ahead * 0.35;
            if skid > 0. && clear(&self.w, f.spot + Y * 0.4, V(ahead.0, f.spot.1 + 0.4, ahead.2)) && below(&self.w, ahead, 2.) < 2. {
                f.spot = f.spot + step;
                self.guards[i].b.p = self.guards[i].b.p + step;
            }
            f.neck = f.neck_at(f.collapse());
        } else {
            f.neck = self.guards[i].b.p + Y * 1.4;
        }
        self.beats(&f, &passed);

        // The eyes: close above the shoulder, following the neck to the floor.
        let sink = soft((f.t - 0.25) / (f.down() - 0.25));
        // Farther from heavy armour, to see the blade slip.
        let room = if f.blow == Blow::Glance { 0.14 } else { 0. };
        // Brought down from the ground, one does not look over their head at first.
        let short = (1. - f.perch / PERCH) * (1. - sink);
        let (back, up) = (0.33 + 0.05 * sink + room + 0.16 * short, 0.68 - 0.06 * sink + room - 0.42 * short);
        let jolt = |at: f32, size: f32| {
            let t = f.t - at;
            if t < 0. { 0. } else { size * (-t * 9.).exp() * (t * 34.).sin() }
        };
        let shake = jolt(0., 0.10 * f.hard) + jolt(f.down(), 0.06 + 0.05 * f.hard);
        // Leaning in for a look at the face, then up.
        let look = soft((f.t - f.down()) / 0.2) * (1. - soft((f.t - OUT) / 0.3));
        let neck = if f.blow == Blow::Glance { f.neck } else { f.neck_calm() };
        let goal = neck - f.ahead * back + Y * (up - 0.05 * look - shake) + f.right() * (0.02 * look);
        let reach = soft(f.t / f.arrive);
        let mut eye = f.eye0 + (goal - f.eye0) * reach + f.rush * f.glide();
        // Never through a wall, whatever the scene would like.
        let chest = self.b.p + Y * 0.8;
        let way = eye - chest;
        let room = wall(&self.scene(), chest, way.unit()) - 0.16;
        if room < way.len() {
            eye = chest + way.unit() * room.max(0.);
        }
        f.eye = eye;
        if !f.over {
            let rise = soft((f.t - (f.end() - 0.22)) / 0.36);
            // On the way there the view turns to what it will look at from there.
            let to = neck + f.ahead * 0.10 - Y * 0.06 - goal.mix(eye, reach);
            let ahead = f.ahead * 1. - Y * 0.15;
            let to = to.unit() * (1. - rise) + ahead.unit() * rise;
            let k = reach;
            let on = f.glide();
            (self.yaw, self.pitch) = (f.yaw0 + f.turning.0 * on, f.pitch0 + f.turning.1 * on);
            // Sideways the view follows the fall, not the neck: right after the impact
            // the neck is straight below, where its direction means nothing.
            self.turn_to(f.ahead, k, 0.);
            self.turn_to(to, 0., k);
            self.pitch += shake * 0.35;
            let gaze = V(self.yaw, self.pitch, 0.);
            f.coast = V(poise::wrap(gaze.0 - f.gaze.0), gaze.1 - f.gaze.1, 0.) * (1. / dt.max(1e-4));
            f.gaze = gaze;
            if f.t >= f.end() {
                self.release_scene(&mut f);
            }
        } else {
            // The view was still on its way up, or had not even begun because the player
            // walked on. Nobody runs along staring at the floor, so it comes up and to
            // rest within the next moment. This only pushes it: the mouse is free again.
            let way = |weight: f32| {
                let s = ((1. - weight) / 0.75).min(1.);
                f.coast * (0.75 * FADE * s * (1. - s) * (1. - s)) + Y * (f.lift * soft(s))
            };
            let left = (f.weight - dt / FADE).max(0.);
            let on = way(left) - way(f.weight);
            self.yaw += on.0;
            self.pitch = (self.pitch + on.1).clamp(-1.52, 1.52);
            f.weight = left;
        }
        self.finish = (f.weight > 0.).then_some(f);
    }
    /// Give the body back to the player. The picture follows softly.
    fn release_scene(&mut self, f: &mut Finish) {
        f.over = true;
        f.lift = (-0.15 - self.pitch).max(0.);
        if f.blow == Blow::Glance {
            // Off their shoulders, backwards.
            self.b.v = f.ahead * -2.8 + Y * 2.4;
            self.sounds.push(Cue::Mantle);
        } else {
            self.b.v = O;
        }
        self.cool = 0.;
    }
    /// The player wants to go on: pressed a key or walks. Tells whether the scene
    /// still says no.
    pub fn hurry(&mut self) -> bool {
        let Some(mut f) = self.finish.filter(|f| !f.over) else { return false };
        if f.t < CANCEL.max(f.down()) {
            return true;
        }
        self.release_scene(&mut f);
        self.finish = Some(f);
        false
    }

    /// Sounds and sparks, each at its moment. Spray and dust: plumes.rs.
    fn beats(&mut self, f: &Finish, passed: &dyn Fn(f32) -> bool) {
        let beat = self.beat;
        let r = |k: u32| rand(beat.wrapping_mul(31).wrapping_add(k)) * 2. - 1.;
        let mut fx = Vec::new();
        let entry = f.neck + f.right() * 0.08 - f.ahead * 0.02;
        if passed(IN) && f.blow == Blow::Blade {
            self.sounds.push(Cue::Plunge);
        }
        if passed(IN) && f.blow == Blow::Glance {
            self.sounds.push(Cue::Parry);
            for k in 0..22 {
                let v = f.right() * (1.6 + 1.4 * r(k)) + Y * (0.9 + 1.4 * r(k + 40)) + f.ahead * (1.4 * r(k + 80));
                fx.push((entry, v * 1.6, 0.20 + 0.12 * r(k + 120), 0xffc27a));
            }
        }
        if let (true, Some(j)) = (passed(SPIKE), f.second) {
            // The launcher on the wrist is already pointing at the second one.
            self.ammo[0] = (self.ammo[0] - 1).max(0);
            self.poise.shoots();
            self.flash = 0.06;
            self.sounds.push(Cue::Vector);
            let away = (self.guards[j].b.p - f.spot).flat().unit();
            self.strike(j, 99, away * 1.6 + Y * 0.8, true);
            self.harvest(j);
            self.say("DOUBLE DROP KILL");
        }
        if passed(f.down()) && f.blow != Blow::Glance {
            self.sounds.push(Cue::Body(f.neck));
            let floor = self.floor_at(self.b.p);
            self.sounds.push(Cue::Land(floor, 0.25 + 0.35 * f.hard));
        }
        if passed(OUT) && f.blow == Blow::Blade {
            self.sounds.push(Cue::Draw);
        }
        self.fx.append(&mut fx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two guards on a wide floor, the player above the first one.
    fn above(up: f32) -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.w = vec![Block::new(V(0., -0.5, 0.), V(30., 0.5, 30.))];
        g.boxes.clear();
        g.doors.clear();
        g.lifts.clear();
        g.slings.clear();
        g.guards.retain(|b| b.role == Role::Guard);
        g.guards.truncate(2);
        for (b, x) in g.guards.iter_mut().zip([0., 0.9]) {
            b.b = body(V(x, 0., -1.));
            b.face = Z * -1.;
            b.wait = 99.;
            // Dazed people stay where they are.
            b.stun = 9.;
        }
        g.b = body(V(0., up, 0.));
        // Nobody sees it coming and walks away.
        g.cloak = 9.;
        g.pitch = -1.2;
        g.yaw = 0.;
        g
    }
    fn run(g: &mut Game, seconds: f32, keys: &[usize]) {
        let mut down = [0; 512];
        keys.iter().for_each(|&k| down[k] = 1);
        for _ in 0..(seconds * 120.) as i32 {
            g.tick(1. / 120., &down);
        }
    }

    #[test]
    fn a_neighbour_dies_by_the_spike() {
        let mut g = above(4.5);
        let spikes = g.ammo[0];
        g.attack(true);
        run(&mut g, 3., &[]);
        let left: Vec<_> = g.guards.iter().map(|b| (b.hp, b.b.p, b.hostile())).collect();
        assert!(g.guards.iter().all(|b| b.hp <= 0) && g.ammo[0] == spikes - 1, "{left:?}");
        // Not without a spike, and not from farther away.
        for far in [false, true] {
            let mut g = above(4.5);
            if far { g.guards[1].b.p.0 = 2. } else { g.ammo[0] = 0 }
            g.attack(true);
            run(&mut g, 3., &[]);
            assert!(g.guards[0].hp <= 0 && g.guards[1].hp > 0);
        }
    }
    /// Boots first, then the blade, and only at the end the steel coming out.
    #[test]
    fn a_drop_is_heard_in_the_right_order() {
        let mut g = above(4.5);
        g.guards.truncate(1);
        g.sounds.clear();
        g.attack(true);
        run(&mut g, 3., &[]);
        let at = |c: Cue| g.sounds.iter().position(|s| *s == c);
        let (hit, stab, out) = (at(Cue::Tackle), at(Cue::Plunge), at(Cue::Draw));
        assert!(hit.is_some() && hit < stab && stab < out, "{:?}", g.sounds);
        assert!(at(Cue::Razor).is_none(), "a swing would cover all of it");
    }
    #[test]
    fn the_scene_ends_by_itself_or_when_the_player_walks_on() {
        let time = |keys: &[usize]| {
            let mut g = above(4.5);
            g.attack(true);
            let (mut n, mut last) = (0, g.eye());
            for _ in 0..500 {
                let down = if g.staged() { keys } else { &[] };
                run(&mut g, 1. / 119., down);
                n += g.staged() as i32;
                // The picture never jumps.
                assert!((g.eye() - last).len() < 0.22, "{} m in one step", (g.eye() - last).len());
                last = g.eye();
            }
            assert!(g.finish.is_none() && g.b.ground && g.guards[0].hp <= 0);
            n as f32 / 120.
        };
        let (whole, short) = (time(&[]), time(&[26]));
        assert!((1.2..1.6).contains(&whole) && short < whole - 0.2, "{whole} {short}");
    }
    /// At the end the view is still turning up. It runs out softly, and so do the eyes,
    /// whether the scene ends by itself or the player walks on.
    #[test]
    fn the_picture_never_stops_dead_at_the_end_of_the_scene() {
        const DT: f32 = 1. / 120.;
        for (up, lethal, keys) in [(4.5, true, &[][..]), (4.5, false, &[]), (9., true, &[]), (4.5, true, &[26])] {
            let mut g = above(up);
            g.guards.truncate(1);
            if lethal { g.attack(true) } else { g.choke() }
            for _ in 0..400 {
                // The thump on the floor may shake the picture. After that it is calm.
                if g.finish.is_some_and(|f| f.t >= f.down() + 0.25) {
                    break;
                }
                g.tick(DT, &[0; 512]);
            }
            assert!(g.finish.is_some(), "{up} m: nobody was hit");
            let mut down = [0; 512];
            keys.iter().for_each(|&k| down[k] = 1);
            let mut last = g.sight();
            g.tick(DT, &down);
            let mut speed = (g.sight().0 - last.0) * (1. / DT);
            let mut turn = (g.sight().2 - last.2) * (1. / DT);
            last = g.sight();
            for _ in 0..150 {
                g.tick(DT, &down);
                let now = g.sight();
                let (v, r) = ((now.0 - last.0) * (1. / DT), (now.2 - last.2) * (1. / DT));
                assert!((r - turn).abs() < 0.6, "{up} m, {:?}: the turn goes from {turn} to {r}", g.finish.map(|f| f.t));
                assert!((v - speed).len() < 1., "{up} m, {:?}: the eyes go from {speed:?} to {v:?}", g.finish.map(|f| f.t));
                (last, speed, turn) = (now, v, r);
            }
            assert!(g.finish.is_none() && (-0.25..0.).contains(&g.pitch), "it ends looking at {}", g.pitch);
        }
    }
    #[test]
    fn walls_keep_the_player_and_the_eyes_in_the_room() {
        for up in [4.5, 9.] {
            let mut g = above(up);
            g.w.push(Block::new(V(0., 5., -2.), V(9., 5., 0.4)));
            g.attack(true);
            for _ in 0..360 {
                run(&mut g, 1. / 119., &[]);
                assert!(g.eye().2 > -1.6 && g.b.p.2 > -1.31 && g.b.p.1 > -0.01, "{:?} {:?}", g.eye(), g.b.p);
            }
            assert!(g.guards[0].hp <= 0);
        }
    }
}
