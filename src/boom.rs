//! Where the picture is taken from.
//!
//! In first person that is simply the eyes. In third person the camera hangs on
//! an invisible boom behind one shoulder: B changes the shoulder, the options set
//! how long the boom is, and it shortens while Glitch is being aimed. A wall
//! behind the player pushes the camera in at once, and it eases out again when
//! there is room, so walking past a pillar does not make the picture jump.
use super::*;

/// The lengths the options offer, in metres: shortest, longest, usual.
pub const LENGTHS: (f32, f32, f32) = (1.5, 5., 3.5);
/// How far to the side of the head the camera hangs.
const ASIDE: f32 = 0.74;
/// Closer than this the head would fill the picture, so the body is not drawn.
const TOO_CLOSE: f32 = 0.55;
/// How far the camera comes down in a slide, as a part of the boom's length: about as far as the
/// body is lower then. And the height above the player's feet at which that ends, in metres.
const SINK: f32 = 0.13;
const LOW: f32 = 0.55;
/// The lens needs this much air on all sides, or its corners look into the wall beside it.
const AIR: f32 = 0.16;

data! {
    /// The state of the boom.
    struct Boom {
        /// The length the player asked for. Set from the options.
        length: f32,
        /// Over the left shoulder instead of the right one.
        left: bool,
        /// Where it is between the shoulders right now, -1 left to 1 right.
        side: f32,
        /// 0 usual length, 1 pulled in for aiming.
        near: f32,
        /// How long it can be before it meets a wall. Grows back slowly.
        room: f32,
        /// How far above the eyes there is air for it. Below a low ceiling the boom lies flat.
        lid: f32,
    }
}
impl Default for Boom {
    fn default() -> Self {
        Self { length: LENGTHS.2, left: false, side: 1., near: 0., room: 99., lid: 99. }
    }
}

impl Game {
    /// Position of the virtual camera for drawing.
    pub fn camera(&self) -> V {
        if let Some(i) = self.remote {
            return self.cams[i].p + self.dir() * 0.35;
        }
        // Right after a Glitch the picture is still on its way (see glitch.rs).
        self.viewpoint() + self.warp.0 * self.lag()
    }
    /// The boom: which way it points from the eyes, and how long it wants to be.
    fn reach_back(&self) -> (V, f32) {
        self.reach_below(self.boom.lid.min(self.room_above()))
    }
    /// The same below a ceiling `lid` above the eyes. A boom that only got shorter there would
    /// end inside the player's head: they hang low where one crawls over rafters.
    fn reach_below(&self, lid: f32) -> (V, f32) {
        let b = &self.boom;
        let length = b.length * (1. - 0.42 * b.near);
        let mut arm = self.dir() * -length
            + Y * (0.16 * length)
            + self.right() * (b.side * ASIDE);
        // In a slide the body lies on the floor, a metre below where the boom is hung. From the usual
        // height it would lie at the very bottom of the picture, behind the row of powers. So the
        // camera comes down with the body and goes up with it again. How far the body is down
        // (glide.rs) never jumps, and neither does this. It stops at `LOW` above the feet, and whoever
        // looks up in a slide has the camera near the floor already: the less the boom rises, the less
        // it comes down.
        let t = self.glide.down.clamp(0., 1.);
        let sink = SINK * length * t * t * (3. - 2. * t) * (arm.1 / (0.16 * length)).clamp(0., 1.);
        arm.1 -= sink.min((self.eye().1 + arm.1 - self.b.p.1 - LOW).max(0.));
        arm.1 = arm.1.min(lid);
        (arm.unit(), arm.len())
    }
    /// How far above the eyes the lens may hang before it touches a ceiling.
    fn room_above(&self) -> f32 {
        let e = self.eye();
        let over = |b: &&Block| (b.p.0 - e.0).abs() < b.h.0 + AIR && (b.p.2 - e.2).abs() < b.h.2 + AIR;
        let low = self.w.iter().filter(over).map(|b| b.p.1 - b.h.1 - e.1).filter(|y| *y > 0.);
        (low.fold(99., f32::min) - AIR).max(0.)
    }
    /// Metres between the eyes and the nearest wall behind them.
    fn room_behind(&self, d: V) -> f32 {
        let e = self.eye();
        let mut free = 999f32;
        for b in self.scene() {
            let thin = b.ray(e, d);
            free = free.min(thin - 0.2);
            // A thin line slips along below a vault or past a corner. What the eyes are already
            // close to does not count, one can always look along a wall.
            let wide = Block { h: b.h + V(AIR, AIR, AIR), ..b }.ray(e, d);
            if wide > 0. {
                free = free.min(wide);
            }
        }
        free.max(0.)
    }
    /// Where the camera belongs when nothing hurries it.
    fn viewpoint(&self) -> V {
        let e = self.eye();
        if !self.third {
            return e;
        }
        let (d, length) = self.reach_back();
        // The lens is in front of the eye, so that is where one has to be.
        e + d * (length.min(self.boom.room).min(self.room_behind(d)) * (1. - self.optic))
    }
    /// Is there enough distance to show the player's own body?
    pub fn body_in_view(&self) -> bool {
        self.third && (self.viewpoint() - self.eye()).len() > TOO_CLOSE
    }
    /// Direction from the eye to whatever is under the crosshair. In third
    /// person the camera sits elsewhere, so the two differ.
    pub fn shot(&self) -> V {
        let d = self.dir();
        if !self.third {
            return d;
        }
        // Start level with the player. Things between the camera and their back
        // are not what the crosshair is about.
        let e = self.eye();
        let o = self.viewpoint();
        let o = o + d * (e - o).dot(d).max(0.);
        let mut t = wall(&self.scene(), o, d).min(40.);
        for g in &self.guards {
            if g.up() {
                t = t.min(bounds(g.b.p, g.size()).ray(o, d))
            }
        }
        // Very close hits would swing the aim sideways.
        (o + d * t.max(1.5) - e).unit()
    }
    /// B: look over the other shoulder.
    pub fn swap_shoulder(&mut self) {
        if self.third {
            self.boom.left = !self.boom.left;
        } else {
            self.say("THE SHOULDER ONLY MATTERS IN THIRD PERSON");
        }
    }
    /// Move the boom. Runs once per step in the player's own time.
    pub fn swing(&mut self, dt: f32) {
        if !self.third {
            // Changing to third person starts at the head and glides back.
            self.boom.room = 0.;
            return;
        }
        let ease = |now: f32, goal: f32, pace: f32| now + (goal - now) * (1. - (-pace * dt).exp());
        // A leap at somebody and what follows is seen from closer and more from the side,
        // or the player's back would hide the victim.
        let scene = self.pounce.is_some() || self.staged() || self.slays();
        let b = &mut self.boom;
        let side = if b.left { -1. } else { 1. } * if scene { 1.45 } else { 1. };
        b.side = ease(b.side, side, if scene { 6. } else { 11. });
        b.near = ease(b.near, (self.aim || scene) as u8 as f32, if scene { 6. } else { 9. });
        let above = self.room_above();
        let b = &mut self.boom;
        // Down at once, up slowly, like the length.
        b.lid = if above < b.lid { above } else { ease(b.lid.min(9.), above.min(9.), 4.) };
        let (d, length) = self.reach_back();
        let free = self.room_behind(d).min(length);
        let b = &mut self.boom;
        b.room = if free < b.room { free } else { ease(b.room, free, 7.) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn yard() -> Game {
        let mut g = Game::new();
        g.menu = false;
        g.guards.clear();
        g.boxes.clear();
        g.doors.clear();
        g.lifts.clear();
        g.slings.clear();
        g.b = body(O);
        g.third = true;
        g.pitch = 0.;
        g.w = vec![Block::new(V(0., -0.5, 0.), V(40., 0.5, 40.))];
        g
    }
    fn wait(g: &mut Game, seconds: f32) {
        for _ in 0..(seconds * 120.) as i32 {
            g.tick(1. / 120., &[0; 512]);
        }
    }
    #[test]
    fn the_camera_changes_shoulders_and_distance() {
        let mut g = yard();
        wait(&mut g, 1.);
        let right = g.camera() - g.eye();
        assert!((right.0 - ASIDE).abs() < 0.02 && (right.2 - LENGTHS.2).abs() < 0.05, "{right:?}");
        g.key(5);
        wait(&mut g, 1.);
        let left = g.camera() - g.eye();
        assert!((left.0 + ASIDE).abs() < 0.02, "{left:?}");
        g.boom.length = LENGTHS.1;
        wait(&mut g, 1.5);
        assert!(((g.camera() - g.eye()).2 - LENGTHS.1).abs() < 0.05);
        // Closer while aiming.
        g.aim = true;
        wait(&mut g, 1.);
        assert!((g.camera() - g.eye()).2 < LENGTHS.1 * 0.65);
    }
    #[test]
    fn walls_push_the_camera_in_at_once_and_let_it_out_slowly() {
        let mut g = yard();
        wait(&mut g, 1.);
        let far = (g.camera() - g.eye()).len();
        g.w.push(Block::new(V(0., 2., 2.), V(5., 2., 0.2)));
        let near = (g.camera() - g.eye()).len();
        assert!(near < 1.9 && g.camera().2 < 1.8, "{near}");
        wait(&mut g, 0.05);
        g.w.pop();
        wait(&mut g, 1. / 60.);
        let now = (g.camera() - g.eye()).len();
        assert!(now < near + 0.5, "{now}");
        wait(&mut g, 1.);
        assert!(((g.camera() - g.eye()).len() - far).abs() < 0.05);
    }
    #[test]
    fn the_camera_stays_below_a_low_ceiling_and_out_of_the_beams_beside_it() {
        let mut g = yard();
        // A ceiling a hand above the eyes that steps down behind the player, like a vault.
        let e = g.eye().1;
        g.w.push(Block::new(V(0., e + 1.25, 0.), V(20., 1., 20.)));
        g.w.push(Block::new(V(0., e + 1.10, 12.), V(20., 1., 10.)));
        for pitch in [-0.6, -0.2, 0., 0.3] {
            for yaw in 0..16 {
                g.pitch = pitch;
                g.yaw = yaw as f32 * 0.3927;
                wait(&mut g, 0.6);
                let c = g.camera();
                let inside = |b: &Block| (0..3).all(|k| {
                    let [p, h, c] = [b.p, b.h, c].map(|v| [v.0, v.1, v.2][k]);
                    (c - p).abs() < h + 0.10
                });
                assert!(!g.w.iter().any(inside), "looking {yaw} {pitch}: {c:?}, eyes {e}");
                assert!((c - g.eye()).len() > 1., "looking {yaw} {pitch}: the camera is in the head");
            }
        }
    }
    #[test]
    fn the_camera_comes_down_with_a_slide_without_a_jump_and_never_as_low_as_the_floor() {
        let held = |keys: &[usize]| {
            let mut all = [0; 512];
            keys.iter().for_each(|k| all[*k] = 1);
            all
        };
        for (pitch, length) in [(0., LENGTHS.2), (0., LENGTHS.0), (0., LENGTHS.1), (-0.5, LENGTHS.2), (0.35, LENGTHS.2), (0.35, LENGTHS.1)] {
            let mut g = yard();
            (g.b.p, g.pitch, g.boom.length) = (V(0., 0., 30.), pitch, length);
            wait(&mut g, 1.);
            let (mut rose, mut slid, mut lowest, mut jolt) = (Vec::new(), 0, 99f32, 0f32);
            let mut last = g.camera() - g.eye();
            for step in 0..420 {
                // W and SHIFT, then CROUCH as well, then only W: into the slide, and out of it running.
                let keys: &[usize] = match step {
                    0..=129 => &[26, 225],
                    130..=215 => &[26, 225, 224],
                    _ => &[26],
                };
                g.tick(1. / 120., &held(keys));
                let c = g.camera();
                let arm = c - g.eye();
                // Against the eyes, so that the run itself does not count: they are what the picture hangs on.
                jolt = jolt.max((arm - last).len());
                last = arm;
                lowest = lowest.min(c.1 - g.b.p.1);
                if g.slide > 0. {
                    slid += 1;
                    rose.push(arm.1);
                }
            }
            assert!(slid > 40, "looking {pitch}: no slide");
            // The longest boom comes down 0.65 m in a quarter of a second: 0.034 m a step at its fastest.
            assert!(jolt < 0.045, "looking {pitch} from {length} m: the camera jumps by {jolt} m in one step");
            // The floor of the yard is at the feet. The lens needs its air above it.
            assert!(lowest > AIR - 0.02, "looking {pitch} from {length} m: the camera is {lowest} m above the floor");
            if pitch == 0. {
                assert!(lowest > LOW - 0.02, "from {length} m: {lowest} m above the floor");
                // It did come down: in the middle of the slide the boom hangs lower than at a run.
                let (before, deep) = (0.16 * length, rose.iter().fold(9f32, |a, b| a.min(*b)));
                assert!(deep < before - 0.1 * length, "from {length} m: {deep} against {before}");
            }
            // And half a second after the slide everything is where it was.
            wait(&mut g, 0.6);
            let arm = g.camera() - g.eye();
            if pitch == 0. {
                assert!((arm.1 - 0.16 * length).abs() < 0.02, "from {length} m: {arm:?}");
            }
        }
    }
    #[test]
    fn the_crosshair_tells_the_truth_over_both_shoulders() {
        // Whatever is under the crosshair is what the shot goes to.
        for left in [false, true] {
            let mut g = yard();
            g.boom.left = left;
            wait(&mut g, 1.);
            g.w.push(Block::new(V(0., 3., -12.), V(9., 3., 0.5)));
            let d = g.dir();
            let seen = g.camera() + d * wall(&g.w, g.camera(), d);
            let shot = g.shot();
            let hit = g.eye() + shot * wall(&g.w, g.eye(), shot);
            assert!((seen - hit).len() < 0.05, "{seen:?} {hit:?}");
        }
    }
}
