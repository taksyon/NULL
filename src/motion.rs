//! What a character is doing, as plain data the simulation owns.
//!
//! The simulation picks an [`Act`] and calls [`Motion::advance`] once per fixed
//! step with the distance the body really moved. The renderer (actor.rs) reads
//! the result and turns it into bone rotations. Nothing here touches OpenGL, and
//! nothing here feeds back into physics.
//!
//! Two ideas carry most of the weight:
//!
//! * **Blending.** Switching acts keeps the previous one alive for a fraction of
//!   a second. The renderer mixes both poses, so a guard lowers into a run
//!   instead of snapping to it.
//! * **Distance drives the legs.** A walk cycle is advanced by metres travelled,
//!   not by seconds. A planted foot then stays where it is on the floor at any
//!   speed, stops when the body stops, and steps backwards when backing up.
use super::*;
use soles::Soles;

/// One thing a character can be doing. Each maps to an animation clip.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Act {
    #[default]
    Idle,
    Walk,
    Run,
    Sneak,
    Talk,
    /// Seated with the hips about 0.5 m above the floor.
    Sit,
    /// Standing at a console and typing.
    Work,
    /// Looking around, tense.
    Alert,
    /// Weapon raised. The legs still walk if the character moves.
    Aim,
    /// Melee swing of 0.70 s, landing at [`Act::STRIKE_HIT`].
    Strike,
    /// Knocked back a step, 0.75 s.
    Stagger,
    /// Kneeling with the hands over the head.
    Cower,
    /// Collapse in 1.3 s, then hold the last frame.
    Fall,
    /// Working on a wall panel at chest height.
    Repair,
    // The rest is for the player, who moves faster than anyone else, and for people
    // the player got hold of. See poise.rs and hero.rs.
    /// Running at about 5 m/s, and flat out.
    Jog,
    Sprint,
    /// Low to the ground, moving or waiting.
    Prowl,
    /// Both feet off the ground.
    Air,
    Slide,
    /// Pulling up onto a ledge.
    Climb,
    /// Struggling in a sleeper hold.
    Held,
    /// Limp over somebody's shoulder.
    Slung,
    /// Seated at a desk and typing.
    Desk,
    // One man alone in his rooms, see evening.rs.
    /// Seated: writes, leans back, rubs his eyes.
    Write,
    /// Takes a book from a shelf, reads in it and puts it back.
    Browse,
    /// Pours a drink at a counter and drinks it.
    Pour,
    /// At a window with the hands behind the back.
    Gaze,
}

impl Act {
    /// Every act, in declaration order. Saved games store the index, so add new
    /// acts at the end.
    pub const ALL: [Self; 27] = [
        Self::Idle,
        Self::Walk,
        Self::Run,
        Self::Sneak,
        Self::Talk,
        Self::Sit,
        Self::Work,
        Self::Alert,
        Self::Aim,
        Self::Strike,
        Self::Stagger,
        Self::Cower,
        Self::Fall,
        Self::Repair,
        Self::Jog,
        Self::Sprint,
        Self::Prowl,
        Self::Air,
        Self::Slide,
        Self::Climb,
        Self::Held,
        Self::Slung,
        Self::Desk,
        Self::Write,
        Self::Browse,
        Self::Pour,
        Self::Gaze,
    ];

    /// Seconds into [`Act::Strike`] when the weapon connects.
    pub const STRIKE_HIT: f32 = 0.30;

    /// Metres covered by one full cycle, two steps, for acts that walk.
    /// These match the strides that tools/pack_actors.py prints, scaled to the
    /// average avatar's leg length.
    pub fn stride(self) -> Option<f32> {
        match self {
            Act::Walk | Act::Sneak => Some(1.46),
            Act::Run => Some(2.31),
            Act::Jog => Some(3.10),
            Act::Sprint => Some(4.20),
            Act::Prowl => Some(1.50),
            // Aiming borrows the walk for its legs.
            Act::Aim => Some(1.46),
            _ => None,
        }
    }

    /// Seconds after which this is complete, for acts with a beginning and an end. Nobody walks
    /// away with the book in the hand.
    pub fn span(self) -> Option<f32> {
        match self {
            Act::Browse => Some(15.),
            Act::Pour => Some(16.5),
            _ => None,
        }
    }

    /// Whether somebody who does this is with his thoughts somewhere else.
    pub fn absorbing(self) -> bool {
        matches!(self, Act::Write | Act::Browse | Act::Pour | Act::Gaze)
    }

    /// Whether this is done standing or walking, as opposed to sitting, lying or flying.
    pub fn on_feet(self) -> bool {
        use Act::*;
        !matches!(self, Sit | Desk | Write | Cower | Fall | Air | Slide | Climb | Held | Slung)
    }

    /// Seconds to fade into this act. Impacts must read at once, while sitting
    /// down should be gentle.
    fn fade(self) -> f32 {
        match self {
            Act::Fall | Act::Stagger | Act::Strike => 0.08,
            Act::Aim => 0.16,
            Act::Climb | Act::Air | Act::Slide => 0.13,
            Act::Held => 0.12,
            Act::Jog | Act::Sprint | Act::Prowl => 0.20,
            Act::Write => 0.85,
            Act::Sit | Act::Desk | Act::Cower => 0.40,
            _ => 0.24,
        }
    }
}

/// Who a character appears to be: body, clothes and armour. The number picks a
/// variation and may be any value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Voss,
    Executive(u8),
    Scientist(u8),
    Civilian(u8),
    Worker(u8),
    Subject(u8),
    Guard,
    Enforcer,
    Marksman,
    Technician,
    Warden,
    Hunter,
    Protector,
}

impl Look {
    /// Security carries a weapon, which changes how the arms are held.
    pub fn armed(self) -> bool {
        matches!(
            self,
            Look::Guard | Look::Enforcer | Look::Marksman | Look::Warden
        )
    }
}

/// What the picture needs to know so that one person is not like the next (habit.rs). It
/// changes no rule and is not saved.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Life {
    /// A number for everybody, from 1 on. 0 is nobody in particular, without any habits.
    pub who: u8,
    /// Something that is different at every stop, for this act and for the one before. Without
    /// it a guard would do the same thing whenever he arrives anywhere.
    pub mood: [u16; 2],
    /// The eyes of the player, for whoever may notice him.
    pub guest: Option<V>,
    /// How alarmed they are, 0 to 1. The lamps on their gear show it (beacon.rs).
    pub alarm: f32,
}

/// Animation state for one character.
#[derive(Clone, Copy, Debug, Default)]
pub struct Motion {
    pub act: Act,
    /// Seconds since `act` began. Give idle characters different starting values
    /// so a room does not breathe in unison.
    pub time: f32,
    /// The act being faded out, and how long it has been running.
    pub last: Act,
    pub last_time: f32,
    /// 0 shows `last` only, 1 shows `act` only.
    pub blend: f32,
    /// What else could be seen when `act` interrupted a fade. Only for the picture, not saved.
    pub echo: Echo,
    /// Net metres walked forwards, negative when backing up.
    pub travel: f32,
    /// Smoothed ground speed in m/s.
    pub speed: f32,
    /// Position in the step cycle, 0..1. Walk, run and sneak share it, so
    /// changing pace never swaps the leading foot.
    pub cycle: f32,
    /// Direction of travel relative to the facing, in radians. The hips turn
    /// this way while the chest keeps facing forwards.
    pub heading: f32,
    /// How far above the body it should be drawn, in metres. Physics lifts people
    /// onto a stair in a single step. This starts at minus the height of the tread
    /// and runs out, so the eye sees a climb. The player's own eyes are
    /// that much lower, and what they aim at depends on it: so it is saved.
    pub trail: f32,
    /// How far the body rose or fell in the step before, in metres.
    pub rise: f32,
    /// How torn the picture of this person is, 0..1, while they jump through space.
    /// Not saved either.
    pub flicker: f32,
    /// How far an umbrella is open and the arm up that holds it, 0..1. Saved, because it falls
    /// from the hand of whoever is killed, and the rules want to know where it lies.
    pub umbrella: f32,
    /// How hard a current shakes this body, 0..1 (cramp.rs). Not saved.
    pub cramp: f32,
    /// Which way a collapse goes: 0 as this person usually would, 1 onto the back,
    /// -1 onto the face. Somebody pushed down has no choice.
    pub supine: i8,
    /// The joints of somebody limp, see heave.rs. Only for the picture, and not saved.
    pub limp: Option<heave::Droop>,
    /// The last moments of somebody taken from behind, see assassin.rs. The same.
    pub dying: Option<assassin::Last>,
    /// The latest blow: which way it pushes in the world, and the seconds since it landed.
    /// Below zero it is still on its way. See reel.rs. Not saved.
    pub blow: V,
    pub blown: f32,
    pub life: Life,
    /// Weapon, head and back of whoever is on duty or afraid (drill.rs). Not saved, and no rule
    /// may read it.
    pub drill: drill::Drill,
    /// Where the feet stand while the body turns above them. Not saved either.
    pub soles: Soles,
    /// How this person walks, and where the feet are (tread.rs). Saved, because steps are heard.
    pub tread: tread::Tread,
}

/// The third pose of an interrupted fade: `last` is mixed with it as they were mixed at that
/// moment, so nothing jumps. It fades out together with `last`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Echo {
    pub act: Act,
    pub time: f32,
    pub mood: u16,
    /// How much of `last` there is in the mixture, like `Motion::blend`. 1 is all of it.
    pub blend: f32,
}
impl Default for Echo {
    fn default() -> Self {
        Self { act: Act::default(), time: 0., mood: 0, blend: 1. }
    }
}

impl Motion {
    /// Switch to an act. Repeating the current act does nothing, so callers can
    /// set it every step.
    pub fn set(&mut self, act: Act) {
        if act == self.act {
            return;
        }
        // Interrupting a fade: whichever of the two is more visible right now becomes the
        // pose to start from, and the other one its echo.
        let ease = |t: f32| t * t * (3. - 2. * t);
        let mood = &mut self.life.mood;
        if self.blend >= 0.5 {
            self.echo = Echo { act: self.last, time: self.last_time, mood: mood[1], blend: self.blend };
            self.last = self.act;
            self.last_time = self.time;
            mood[1] = mood[0];
        } else if ease(self.blend) > (1. - ease(self.echo.blend)) * (1. - ease(self.blend)) {
            // Unless there is an echo already of which one sees more.
            self.echo = Echo { act: self.act, time: self.time, mood: mood[0], blend: 1. - self.blend };
        }
        mood[0] = mood[0].wrapping_mul(25173).wrapping_add(13849);
        self.act = act;
        self.time = 0.;
        self.blend = 0.;
    }

    /// Advance by one simulation step. `displacement` is the movement that
    /// remained after collisions, in metres, so walking into a wall stops the legs.
    pub fn advance(&mut self, displacement: V, facing: V, dt: f32) {
        self.time += dt;
        self.last_time += dt;
        self.echo.time += dt;
        if self.blown < 0. && self.blown + dt >= 0. {
            self.drill.jolted(self.blow, facing.0.atan2(facing.2));
        }
        self.blown += dt;
        // Somebody who sat or crouched falls over, they do not collapse at once.
        let low = self.act == Act::Fall && matches!(self.last, Act::Sit | Act::Desk | Act::Write | Act::Cower);
        // Getting up in peace takes its time. Whoever is frightened does something else than Idle.
        let rises = self.act == Act::Idle && matches!(self.last, Act::Sit | Act::Desk | Act::Write);
        self.blend = (self.blend + dt / if low { 0.18 } else if rises { 0.95 } else { self.act.fade() }).min(1.);

        let step = displacement.flat();
        let distance = step.len();
        let forward = facing.flat().unit();
        let left = V(forward.2, 0., -forward.0);
        let (ahead, aside) = (step.dot(forward), step.dot(left));
        // Play the cycle in reverse when the movement is mostly backwards.
        let sign = if ahead < -0.3 * distance { -1. } else { 1. };
        self.travel += sign * distance;
        // Whoever has a manner of walking takes steps of their own length, see below.
        let own = self.tread.manner > 0 && !matches!(self.act, Act::Sneak | Act::Prowl);
        if let Some(stride) = self.act.stride().or(self.last.stride()).filter(|_| !own) {
            self.cycle = (self.cycle + sign * distance / stride).rem_euclid(1.);
        }

        // A jump this size out of nowhere is a stair. In a deep fall, faster than 18 m/s,
        // every step is that long, but there the one before was just as long.
        self.trail *= (-13. * dt).exp();
        let sudden = (displacement.1 - self.rise).abs() > 0.08;
        self.rise = displacement.1;
        if (0.15..0.4).contains(&displacement.1.abs()) && sudden && distance < 0.3 {
            self.trail = (self.trail - displacement.1).clamp(-0.45, 0.45);
        }

        // Smooth over about 80 ms to hide collision jitter.
        let ease = (dt * 12.).min(1.);
        self.speed += (distance / dt.max(1e-6) - self.speed) * ease;
        let heading = if distance > 0.1 * dt {
            // Sidesteps turn the hips up to about 65 degrees, which still leaves
            // the waist looking connected.
            (aside * sign).atan2(ahead.abs()).clamp(-1.15, 1.15)
        } else {
            0.
        };
        self.heading += (heading - self.heading) * ease;
        self.drill.advance(displacement, facing.0.atan2(facing.2), self.act, self.cycle, self.speed, dt);
        self.soles.advance(facing.0.atan2(facing.2), self.speed < 0.2 && self.act.on_feet(), dt);
        if self.tread.manner > 0 {
            let mut cycle = self.cycle;
            self.tread.brace(self.last, self.act, self.blend);
            self.tread.advance(self.act, step, facing.0.atan2(facing.2), self.speed, self.heading, sign < 0., &mut cycle, dt);
            if own {
                self.cycle = cycle;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const DT: f32 = 1. / 120.;

    #[test]
    fn set_restarts_once_and_fades_from_the_visible_act() {
        let mut m = Motion::default();
        m.set(Act::Walk);
        for _ in 0..60 {
            m.advance(Z * 0.01, Z, DT);
        }
        assert_eq!(m.blend, 1.);
        let time = m.time;
        m.set(Act::Walk);
        assert_eq!(m.time, time);
        m.set(Act::Run);
        assert_eq!(
            (m.act, m.last, m.time, m.blend),
            (Act::Run, Act::Walk, 0., 0.)
        );
        assert_eq!(m.last_time, time);
        // Cut short before the run is visible, so the walk stays the source.
        m.advance(O, Z, DT);
        m.set(Act::Fall);
        assert_eq!((m.act, m.last), (Act::Fall, Act::Walk));
    }

    #[test]
    fn stairs_are_climbed_smoothly() {
        let mut m = Motion::default();
        let (mut body, mut seen) = (0f32, 0f32);
        for i in 0..240 {
            // One tread of 25 cm for every 35 cm forwards, at walking pace.
            let up = if i % 21 == 20 { 0.25 } else { 0. };
            body += up;
            m.advance(Z * (2. * DT) + Y * up, Z, DT);
            let now = body + m.trail;
            assert!((-0.001..0.035).contains(&(now - seen)), "a jerk of {}", now - seen);
            seen = now;
        }
        for _ in 0..120 {
            m.advance(O, Z, DT);
        }
        assert!(m.trail.abs() < 0.001);
    }

    /// Fifteen metres down and beyond: the eyes never stop on the way.
    #[test]
    fn a_deep_fall_is_not_taken_for_a_flight_of_stairs() {
        let mut m = Motion::default();
        for i in 0..200 {
            m.advance(Y * (-22. * i as f32 * DT * DT), Z, DT);
            assert_eq!(m.trail, 0., "held back at {} m/s", 22. * i as f32 * DT);
        }
    }

    #[test]
    fn legs_follow_distance_and_direction() {
        let stride = Act::Walk.stride().unwrap();
        for steps in [40, 160] {
            // The same half stride at two speeds ends on the same frame.
            let mut m = Motion::default();
            m.set(Act::Walk);
            for _ in 0..steps {
                m.advance(X * (stride * 0.5 / steps as f32), X, DT);
            }
            assert!((m.cycle - 0.5).abs() < 1e-4 && m.heading.abs() < 1e-4);
            m.advance(X * (stride * -0.25), X, DT);
            assert!((m.cycle - 0.25).abs() < 1e-4);
            assert!((m.travel - stride * 0.25).abs() < 1e-4);
        }
        // Left of +Z is +X.
        let mut m = Motion::default();
        for _ in 0..120 {
            m.advance(X * 0.01, Z, DT);
        }
        assert!(m.heading > 1. && (m.speed - 1.2).abs() < 0.01);
        for _ in 0..120 {
            m.advance(O, Z, DT);
        }
        assert!(m.heading.abs() < 0.01 && m.speed < 0.01);
    }
}
