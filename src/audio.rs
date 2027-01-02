//! Everything the player hears.
//!
//! The simulation never touches sound samples. It reports two things:
//!
//! * [`Cue`]s, one per event: "a door opened here", "the player landed on metal".
//! * One [`Ambience`] per frame, describing the space around the listener:
//!   indoors or out, how high up, how tense, which machines are humming nearby.
//!
//! The [`Mixer`] turns those into stereo audio. Its parts, in signal order:
//!
//! ```text
//!   Cue ──> cues.rs   which recording, how loud, how far it carries
//!             │
//!             v
//!           voice.rs  one playing clip: distance, left/right, muffling ─┐
//!   Ambience ─┬─> beds.rs   rain, wind, city, vents, hums ──────────────┤
//!             ├─> far.rs    sirens and trains streets away ────────────┤
//!             ├─> arcing.rs the ARC while it burns ─────────────────────┤
//!             ├─> rush.rs   wind in the ears of a falling player ───────┤
//!             ├─> winch.rs  the motor of the grapple ───────────────────┤
//!             ├─> shimmer.rs the mist at the target of a Glitch ───────┤
//!             ├─> piano.rs  the grand piano, recorded in grand.rs ───────┤
//!             │                                                        ├─> mixer.rs ─> speakers
//!             ├─> reverb.rs  echoes of the current room ───────────────┤
//!             └─> score.rs   music layers that follow tension ─────────┘
//! ```
//!
//! `bank.rs` holds the recordings, `dsp.rs` the small filters everything shares
//! and `speaker.rs` the thread that feeds SDL.
//!
//! Two rules keep the output clean. Audio is made in blocks of at most
//! [`dsp::BLOCK`] frames, with decisions made once per block. And any value that
//! can change while sound is playing slides to its new setting instead of
//! jumping, because a jump in volume is a step in the waveform, heard as a click.
use super::{glazing::Make, grapple::Stuff, loads::Load, V};

// The parts described above. Only the mixer and the speaker are visible outside.
mod arcing;
#[cfg(test)]
mod balance;
mod bank;
mod beds;
mod cues;
mod drift;
mod dsp;
mod far;
mod grand;
mod mixer;
mod piano;
mod reverb;
mod rush;
mod shimmer;
mod skid;
mod score;
mod speaker;
pub mod stations;
#[cfg(test)]
mod tests;
mod voice;
mod winch;

pub use mixer::Mixer;
pub use piano::Touch;
pub use speaker::{Frame, Speaker};
pub use winch::Winding;

/// What a foot lands on. Selects the footstep recordings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Floor {
    Stone,
    Metal,
    /// Thin sheet steel with nothing but air under it: the big ventilation ducts.
    Duct,
    Carpet,
    Water,
    Glass,
}

/// What a guard is saying. Each has three spoken variants by different voices.
/// `Scream` is a civilian and the only one not heard through a helmet radio.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bark {
    Curious,
    Investigate,
    Spotted,
    Lost,
    Search,
    AllClear,
    BodyFound,
    Missing,
    PowerOut,
    Pain,
    Scream,
    Report,
    // Calls between those who fight and search together (teamwork.rs).
    Left,
    Right,
    Stairs,
    Exit,
    Push,
    Hold,
    Go,
    Shifts,
    Alone,
    Room,
    Call,
    Here,
    Silent,
    Wake,
}

/// One sound event. Variants holding a [`V`] happen at that point in the world
/// (metres). The rest belong to the player and play centred.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    Glitch,
    Power,
    Switch,
    Vector,
    /// The left hand closes to fire: a sleeve pulled tight, and the launcher locks.
    Fist,
    Razor,
    /// A cut with the blade. Each of them moves the air in its own way.
    Cut(crate::cuts::Stroke),
    /// The edge jumps back from a wall.
    Notch,
    /// What a swing meets: flesh, or steel if true. Heard when the edge gets there.
    Struck(bool),
    /// The blade going into somebody.
    Contact,
    /// The blade stopping a blow or a shot, or boots on armour.
    Clang,
    /// An arm around somebody's neck.
    Seize,
    /// Between two places: the second half of a Glitch, when the picture comes back.
    Rift,
    /// Impulse. True when it pulls instead of pushing.
    Well(bool),
    /// Landing on somebody's shoulders with both boots.
    Tackle,
    /// The blade going in from above, slowly enough to hear it.
    Plunge,
    /// The blade being drawn out again.
    Draw,
    /// Leaping at somebody below, when the world begins to pull.
    Dive,
    /// Arriving there with the blade first: steel, flesh and two bodies in one instant.
    Slice,
    /// The blade being torn out of somebody.
    Rend,
    /// A glove over somebody's mouth, and what is left of the shout. True for a high voice.
    Muffle(bool),
    /// The blade drawn across a throat.
    Slit,
    /// The blade turned round while it is in.
    Wrench,
    /// A boot into the hollow of a knee or the small of a back.
    Kick,
    /// Somebody dropping to their knees.
    Knees(V),
    /// A weapon that slipped out of somebody's hands, and an open umbrella, landing.
    Gear(V),
    Canopy(V),
    /// The lens of a stolen camera, finding its focus.
    Lens,
    /// The second jump in midair.
    Boost,
    /// A hand or a boot on a rung, a pipe or the inside of a duct.
    Rung,
    /// Pulling up onto a ledge or over the end of a ladder: cloth, boots, breath.
    Haul,
    /// Heaving a body off the shoulder.
    Heave,
    /// A small switch on the launcher.
    Flick,
    /// The ARC: true when it strikes, false when it breaks off. While it burns, the
    /// sound of it follows `Game::arc`.
    Arc(bool),
    /// Player footstep. Loudness runs from 0 (creeping) to 1 (sprinting).
    Step(Floor, f32),
    /// Player landing. Loudness 0..1 with fall speed.
    Land(Floor, f32),
    Slide,
    /// The player's weight comes down at the start of a slide, on this kind of floor. What
    /// follows lasts as long as the slide: audio/skid.rs.
    Skid(Floor),
    /// A boot finds hold at the end of a slide.
    Foothold(Floor),
    /// Water under a player's sole on the wet street: 0 a careful step, 1 a sprint.
    Wet(f32),
    Mantle,
    Parry,
    Hurt,
    Pickup,
    Objective,
    /// Not enough Flux, a locked door, or an empty launcher.
    Denied,
    /// True when time slows, false when it resumes.
    Overclock(bool),
    /// True on fading out of sight, false on reappearing.
    Blackout(bool),
    /// A guard firing.
    Guard(V),
    Lure(V),
    GuardStep(V, Floor),
    /// Something heavy hitting something hard. Strength 0..1 picks the size.
    Crash(V, f32),
    /// A body thrown against something, or fallen from high up. Strength 0..1. For
    /// somebody who only sinks to the floor there is Body.
    Slam(V, f32),
    /// A pane breaking: which kind of glass, and seconds until whatever broke it gets there.
    Glass(V, Make, f32),
    /// What becomes of it (shards.rs), each with a strength of 0..1: crumbs pouring down,
    /// a blade of glass bursting on the floor, torn mesh rattling.
    Hail(V, f32),
    Shard(V, f32),
    Mesh(V, f32),
    /// A boot on broken glass, on top of the usual step. Without a place it is the
    /// player's own.
    Crunch(Option<V>, f32),
    /// A bottle bursting, a bottle touching something, and an empty can hitting
    /// the ground with a strength of 0..1.
    Smash(V),
    Clink(V),
    Can(V, f32),
    /// Something leaving the player's hand.
    Whoosh,
    Blast(V),
    Spark(V),
    /// True for opening.
    Door(V, bool),
    /// True on departure, false on arrival.
    Lift(V, bool),
    /// True when power comes on.
    Breaker(V, bool),
    Splash(V),
    /// Drops of blood coming down all around. 0..1 for how many.
    Spatter(V, f32),
    /// A rat has an opinion.
    Squeak(V),
    /// A rat in a hurry.
    Patter(V),
    /// Adhesive foam bursting, and boots tearing loose from it.
    Glue(V),
    Unglue(V),
    /// Hooking on to a rope, or letting go of a lever.
    Reel,
    /// The lens in the mask swings in front of the eye, or away.
    Optic(bool),
    /// It takes another step, the so-many-th.
    Zoom(usize),
    /// The grapple (grapple.rs): the claw leaves the launcher, it bites into something, the
    /// line snaps tight, the claw lets go, and it is back in the launcher. In between the
    /// motor follows `Game::grapple`, see audio/winch.rs.
    Cast,
    Bite(V, Stuff),
    Taut,
    Unhook(V),
    Latch,
    /// A shot that has missed (stray.rs): the drum brakes the line, the claw knocks against
    /// something, 0..1 for how hard, and is dragged along it.
    Brake,
    Clatter(V, Stuff, f32),
    Scrape(V, Stuff),
    /// The Retriever: let loose or on the attack, angry, and on the trail.
    Howl(V),
    Snarl(V),
    Sniff(V),
    /// The Protector: coils charging, a jump, and his field taking a blow.
    Charge(V),
    Blink(V),
    Ward(V),
    /// A steam valve giving way.
    Burst(V),
    /// A fire being put out, and lit again.
    Douse(V),
    /// The horn of a parked car, and the two short ones when it gives up.
    Honk(V),
    Chirp(V),
    Kindle(V),
    /// Something going up in flames, an extinguisher bursting, and one in use (blaze.rs).
    Ignite(V),
    Powder(V),
    /// A vending machine at work, and one that has been kicked.
    Vend(V),
    Dent(V),
    /// The dial of a radio (radio.rs).
    Dial(V),
    /// A cable breaking, one that bears a swinging load, and that load arriving (loads.rs).
    Snap(V),
    Creak(V),
    Wreck(V, Load),
    Puff(V),
    /// A person hitting the ground.
    Body(V),
    Alarm(V),
    Bark(V, Bark),
    /// A line of the script, by the name of its recording. Without a place it is
    /// heard right at the ear.
    Say(Option<V>, &'static str),
    /// Break that line off.
    Hush(&'static str),
    /// The arcade machine (moth.rs): a half tone from its middle note, and whether it is long.
    Chip(V, i32, bool),
    /// The grand piano on the fifth floor: a key or the pedal (piano.rs).
    Piano(V, Touch),
}

impl Cue {
    /// Where the sound comes from, or `None` for the player's own sounds.
    /// The simulation uses this to test for walls in between.
    pub fn at(&self) -> Option<V> {
        use Cue::*;
        match *self {
            Guard(p)
            | Lure(p)
            | GuardStep(p, _)
            | Crash(p, _)
            | Slam(p, _)
            | Glass(p, ..)
            | Bite(p, _)
            | Unhook(p)
            | Clatter(p, ..)
            | Chip(p, ..)
            | Scrape(p, _)
            | Hail(p, _)
            | Shard(p, _)
            | Mesh(p, _)
            | Smash(p)
            | Clink(p)
            | Can(p, _)
            | Blast(p)
            | Spark(p)
            | Door(p, _)
            | Lift(p, _)
            | Breaker(p, _)
            | Splash(p)
            | Spatter(p, _)
            | Squeak(p)
            | Patter(p)
            | Glue(p)
            | Unglue(p)
            | Howl(p)
            | Snarl(p)
            | Sniff(p)
            | Charge(p)
            | Blink(p)
            | Ward(p)
            | Burst(p)
            | Douse(p)
            | Honk(p)
            | Chirp(p)
            | Kindle(p)
            | Ignite(p)
            | Powder(p)
            | Vend(p)
            | Dial(p)
            | Dent(p)
            | Snap(p)
            | Creak(p)
            | Wreck(p, _)
            | Puff(p)
            | Knees(p)
            | Gear(p)
            | Canopy(p)
            | Body(p)
            | Alarm(p)
            | Bark(p, _)
            | Piano(p, _)
            | Crunch(Some(p), _) => Some(p),
            Say(p, _) => p,
            _ => None,
        }
    }
}

/// How long a recording from the sound bank lasts, in seconds.
pub fn length(clip: &str) -> f32 {
    let c = bank::bank().clip(clip);
    c.data.len() as f32 / (c.speed * dsp::RATE)
}

/// The player's head: position in metres and heading in radians.
#[derive(Clone, Copy, Debug, Default)]
pub struct Listener {
    pub ear: V,
    pub yaw: f32,
}

/// A machine or fixture that makes a continuous sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hum {
    Fan,
    Transformer,
    Servers,
    Neon,
    Water,
    Steam,
    /// Wood burning in a drum.
    Fire,
    /// A radio that is tuned to this station (radio.rs), and one between two stations.
    Radio(usize),
    Crackle,
    Alarm,
    /// A fire bell, and a sprinkler (sprinkle.rs).
    Bell,
    Shower,
}

/// The listener's surroundings this frame. Values may jump freely between
/// frames, such as when Glitch moves the player indoors. The mixer smooths them.
#[derive(Clone, Debug, Default)]
pub struct Ambience {
    /// Listener position in metres.
    pub ear: V,
    /// Listener heading in radians.
    pub yaw: f32,
    /// 0 in the open, 1 fully inside a building.
    pub indoors: f32,
    /// 0 at street level or above, 1 in the undercity.
    pub underground: f32,
    /// Metres above the street. Brings in wind and thins out traffic.
    pub height: f32,
    /// Size of the space for echoes: 0 is outdoors or a closet, 1 a great hall.
    pub room: f32,
    /// Drives the score: 0 calm, 0.5 being searched for, 1 in combat.
    pub tension: f32,
    /// Overclock is active.
    pub slow: bool,
    /// Blackout is active.
    pub cloaked: bool,
    /// A menu is open.
    pub paused: bool,
    /// Thunderclaps heard since the mission began, and how close the last one
    /// was. The mixer plays one whenever the count changes.
    pub claps: (i32, f32),
    /// Share of the building's circuits that are live, 0..1. Silences vents and
    /// public address when the power is cut.
    pub power: f32,
    /// Nearby machines: position, kind, gain 0..1, and muffle 0 (clear) to 1
    /// (behind walls). Leave out machines that are switched off.
    pub hums: Vec<(V, Hum, f32, f32)>,
    /// The ARC, while it burns: how strongly, 0..1, where it ends, and how much is
    /// between there and the ear (as for machines).
    pub arc: Option<(f32, V, f32)>,
    /// How fast the air goes past the ears. 0 on foot and in a plain jump, 1 in a deep
    /// fall, and up to 1.6 while the world throws the player at somebody.
    pub rush: f32,
    /// The winch of the grapple, while its line is out.
    pub winch: Option<Winding>,
    /// The player slides: on what, and how hard, 0..1 (audio/skid.rs).
    pub skid: Option<(Floor, f32)>,
    /// How strongly the mist rises where a Glitch would end, 0..1 (audio/shimmer.rs).
    pub mist: f32,
    /// The grand piano: `Some` when it is close enough to be played soon, true while the player
    /// sits at it. Then the score holds its breath.
    pub piano: Option<bool>,
    /// How much a radio fills the place where the listener stands, 0..1. The score makes room for it,
    /// unless there is danger.
    pub tuned: f32,
}
